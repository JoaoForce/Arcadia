use std::collections::{BTreeMap, BTreeSet, HashMap};

use actix_web::{
    HttpResponse,
    web::{Data, Path, Query},
};
use arcadia_common::{
    error::{Error, Result},
    nzb::parse_release_name,
};
use arcadia_storage::models::{
    nzb::{
        EpisodeCompletenessSlot, NzbBatchFileSubjectRow, NzbCatalogGapItem, NzbCatalogGapsQuery,
        NzbCatalogGapsResponse, NzbCompletenessReleaseRow, NzbTitleAnimeMetadataRow,
        SeasonCompletenessRow, TitleCompletenessResponse, TitleSiblingSeasonLink,
        UpsertNzbTitleAnimeMetadata,
    },
    title_group::ContentType,
};
use serde_json::Value;

use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::anime_hub_service::{
        fetch_tmdb_tv_season_counts, resolve_and_optionally_import_anime, trustworthy,
    },
};

const MAX_DISPLAY_SLOTS: u32 = 200;
const MAX_SAMPLE_MISSING_CODES: usize = 6;

#[derive(Clone, Copy)]
pub struct CompletenessMeta<'a> {
    pub total_episodes: Option<i32>,
    pub aired_episodes: Option<i32>,
    pub primary_season: Option<i16>,
    pub season_episode_counts: Option<&'a Value>,
    pub episode_titles: Option<&'a Value>,
    pub format_kind: Option<&'a str>,
}

#[derive(Default)]
struct EpisodeHit {
    individual_hits: u32,
    pack_hits: u32,
    raw_episode_number: Option<i32>,
}

#[derive(Default)]
struct SeasonCoverage {
    has_season_pack: bool,
    full_season_pack: bool,
    full_season_pack_releases: u32,
    episodes: BTreeMap<i32, EpisodeHit>,
    max_seen_episode: i32,
    unnumbered_special_releases: u32,
}

pub struct ComputedCompleteness {
    pub response: TitleCompletenessResponse,
    pub sample_missing_codes: Vec<String>,
    pub individual_episodes: u32,
    pub missing_episodes: u32,
    pub has_season_pack: bool,
}

fn parse_season_episode_counts(val: Option<&Value>) -> BTreeMap<i16, u32> {
    let mut out = BTreeMap::new();
    let Some(Value::Object(map)) = val else {
        return out;
    };
    for (k, v) in map {
        if let Ok(season_num) = k.parse::<i16>()
            && season_num > 0
            && let Some(count) = v.as_u64()
            && count > 0
            && let Ok(count_u32) = u32::try_from(count)
        {
            out.insert(season_num, count_u32);
        }
    }
    out
}

fn is_special_release(special_kind: Option<&str>, season: Option<i16>) -> bool {
    if season == Some(0) {
        return true;
    }
    matches!(
        special_kind.map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("special" | "ova" | "ona")
    )
}

fn is_ignored_release_kind(special_kind: Option<&str>) -> bool {
    matches!(
        special_kind.map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("ncopening" | "ncending")
    )
}

fn lookup_episode_title(
    episode_titles: Option<&Value>,
    season_number: i16,
    primary_season: i16,
    ep: i32,
) -> Option<String> {
    let map = episode_titles?.as_object()?;
    let code_key = format!("S{season_number:02}E{ep:02}");
    let raw = map
        .get(&code_key)
        .or_else(|| {
            if season_number == primary_season {
                map.get(&ep.to_string())
            } else {
                None
            }
        })
        .and_then(Value::as_str)?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn parse_batch_file_episodes(
    files: &[NzbBatchFileSubjectRow],
    default_season: i16,
) -> Vec<(i16, i32, Option<i32>)> {
    let mut parsed_hits = Vec::new();
    let mut seen = BTreeSet::new();
    for f in files {
        let candidate = f
            .filename
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&f.subject);
        let parsed = parse_release_name(candidate);
        let season = if is_special_release(
            parsed
                .special_kind
                .map(|k| format!("{k:?}").to_ascii_lowercase())
                .as_deref(),
            parsed.season.and_then(|s| i16::try_from(s).ok()),
        ) {
            0
        } else {
            parsed
                .season
                .and_then(|s| i16::try_from(s).ok())
                .unwrap_or(default_season)
        };
        if let Some(ep) = parsed.episode.map(i32::from).filter(|&e| e > 0) {
            let end = parsed
                .episode_end
                .map(i32::from)
                .filter(|&e| e >= ep && e - ep < 1000)
                .unwrap_or(ep);
            for slot in ep..=end {
                if seen.insert((season, slot)) {
                    parsed_hits.push((season, slot, parsed.absolute_episode.map(i32::from)));
                }
            }
        } else if let Some(abs_ep) = parsed.absolute_episode.map(i32::from).filter(|&e| e > 0)
            && seen.insert((season, abs_ep))
        {
            parsed_hits.push((season, abs_ep, Some(abs_ep)));
        }
    }
    parsed_hits
}

pub fn is_episodic_title(content_type: &ContentType, format_kind: Option<&str>) -> bool {
    if matches!(
        content_type,
        ContentType::Movie | ContentType::Music | ContentType::Book
    ) {
        return false;
    }
    !format_kind.is_some_and(|f| f.eq_ignore_ascii_case("Filme"))
}

fn map_raw_episode_to_season(
    season: i16,
    raw_ep: i32,
    abs_ep: Option<i32>,
    season_counts: &BTreeMap<i16, u32>,
) -> (i32, Option<i32>) {
    if season > 1 {
        let prior_offset: i32 = season_counts
            .iter()
            .filter(|(s, _)| **s > 0 && **s < season)
            .map(|(_, c)| i32::try_from(*c).unwrap_or(0))
            .sum();
        let expected_cur = season_counts
            .get(&season)
            .copied()
            .and_then(|c| i32::try_from(c).ok())
            .unwrap_or(0);
        // A valid season-local episode takes precedence over an inferred offset.
        if prior_offset > 0
            && raw_ep > prior_offset
            && (abs_ep == Some(raw_ep) || (expected_cur > 0 && raw_ep > expected_cur))
        {
            let mapped = raw_ep - prior_offset;
            if expected_cur == 0 || mapped <= expected_cur {
                return (mapped, Some(raw_ep));
            }
        }
    }
    let raw_hint = abs_ep.filter(|&a| a != raw_ep);
    (raw_ep, raw_hint)
}

pub fn compute_title_completeness(
    title_group_id: i32,
    is_episodic: bool,
    meta: CompletenessMeta<'_>,
    releases: &[NzbCompletenessReleaseRow],
    batch_files_by_release: &HashMap<i64, Vec<NzbBatchFileSubjectRow>>,
    sibling_seasons: Vec<TitleSiblingSeasonLink>,
) -> ComputedCompleteness {
    let total_loaded_releases = releases.len();
    if !is_episodic {
        return ComputedCompleteness {
            response: TitleCompletenessResponse {
                title_group_id,
                is_episodic: false,
                total_loaded_releases,
                covered_episodes: 0,
                expected_episodes: 0,
                completion_percent: 0,
                has_absolute_numbering: false,
                count_source: "inferred".to_owned(),
                season_division_note: None,
                sibling_seasons: Vec::new(),
                seasons: Vec::new(),
            },
            sample_missing_codes: Vec::new(),
            individual_episodes: 0,
            missing_episodes: 0,
            has_season_pack: false,
        };
    }

    let season_counts = parse_season_episode_counts(meta.season_episode_counts);
    let primary_season = meta.primary_season.unwrap_or(1).max(1);

    let (count_source, mut expected_by_season): (&'static str, BTreeMap<i16, u32>) =
        if !season_counts.is_empty() {
            let mut map = BTreeMap::new();
            if let Some(ps) = meta.primary_season.filter(|&s| s > 0) {
                if let Some(&cnt) = season_counts.get(&ps) {
                    map.insert(ps, cnt);
                } else {
                    map.clone_from(&season_counts);
                }
            } else {
                map.clone_from(&season_counts);
            }
            ("tmdb", map)
        } else if let Some(total) = meta.total_episodes.filter(|&n| n > 0) {
            let mut map = BTreeMap::new();
            map.insert(primary_season, u32::try_from(total).unwrap_or(0));
            ("official", map)
        } else if let Some(aired) = meta.aired_episodes.filter(|&n| n > 0) {
            let mut map = BTreeMap::new();
            map.insert(primary_season, u32::try_from(aired).unwrap_or(0));
            ("aired", map)
        } else {
            ("inferred", BTreeMap::new())
        };

    let mut coverage: BTreeMap<i16, SeasonCoverage> = BTreeMap::new();
    let mut has_absolute_numbering = false;

    for r in releases {
        let mut season_opt = r.season;
        let mut ep_opt = r.episode;
        let mut ep_end_opt = r.episode_end;
        let mut abs_opt = r.absolute_episode;
        let mut special_kind = r.special_kind.clone();
        let mut is_batch = r.is_batch;

        if season_opt.is_none() && ep_opt.is_none() && abs_opt.is_none() {
            let parsed = parse_release_name(&r.release_name);
            season_opt = parsed.season.and_then(|v| i16::try_from(v).ok());
            ep_opt = parsed.episode.and_then(|v| i16::try_from(v).ok());
            ep_end_opt = parsed.episode_end.and_then(|v| i16::try_from(v).ok());
            abs_opt = parsed.absolute_episode.and_then(|v| i16::try_from(v).ok());
            if special_kind.is_none() {
                special_kind = parsed
                    .special_kind
                    .map(|k| format!("{k:?}").to_ascii_lowercase());
            }
            is_batch = is_batch || parsed.is_batch;
        } else if is_batch && (ep_opt.is_none() || ep_end_opt.is_none()) {
            let parsed = parse_release_name(&r.release_name);
            let parsed_start = parsed.episode.and_then(|v| i16::try_from(v).ok());
            if season_opt
                .zip(parsed.season)
                .is_none_or(|(s, n)| i16::try_from(n).ok() == Some(s))
                && (ep_opt.is_none() || ep_opt == parsed_start)
            {
                ep_opt = ep_opt.or(parsed_start);
                ep_end_opt =
                    ep_end_opt.or_else(|| parsed.episode_end.and_then(|v| i16::try_from(v).ok()));
            }
        }

        if is_ignored_release_kind(special_kind.as_deref()) {
            continue;
        }

        let is_standalone_special_title = season_counts.is_empty()
            && matches!(
                meta.format_kind.map(|s| s.to_ascii_lowercase()).as_deref(),
                Some("especial" | "special" | "ova" | "ona")
            );
        let is_special = is_special_release(special_kind.as_deref(), season_opt);
        let season_num = if is_special && !(is_standalone_special_title && season_opt.is_none()) {
            0
        } else {
            season_opt.unwrap_or(primary_season).max(1)
        };

        let file_eps = if is_batch && ep_end_opt.is_none() {
            parse_batch_file_episodes(
                batch_files_by_release
                    .get(&r.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                season_num,
            )
        } else {
            Default::default()
        };
        if file_eps.is_empty()
            && let Some(ep_start_raw) = ep_opt.or(abs_opt).map(i32::from).filter(|&e| e > 0)
        {
            let ep_end_raw = ep_end_opt
                .map(i32::from)
                .filter(|&e| e >= ep_start_raw && e - ep_start_raw < 1000);
            let is_range_batch = is_batch || ep_end_raw.is_some_and(|e| e > ep_start_raw);
            let end_val = ep_end_raw.unwrap_or(ep_start_raw);
            let season_entry = coverage.entry(season_num).or_default();
            if is_range_batch {
                season_entry.has_season_pack = true;
            }
            for raw_ep in ep_start_raw..=end_val {
                let (slot_ep, raw_hint) = map_raw_episode_to_season(
                    season_num,
                    raw_ep,
                    abs_opt.map(i32::from),
                    &season_counts,
                );
                if raw_hint.is_some_and(|raw| raw != slot_ep) {
                    has_absolute_numbering = true;
                }
                let hit = season_entry.episodes.entry(slot_ep).or_default();
                if is_range_batch {
                    hit.pack_hits = hit.pack_hits.saturating_add(1);
                } else {
                    hit.individual_hits = hit.individual_hits.saturating_add(1);
                }
                if hit.raw_episode_number.is_none() && raw_hint.is_some() {
                    hit.raw_episode_number = raw_hint;
                }
                season_entry.max_seen_episode = season_entry.max_seen_episode.max(slot_ep);
            }
            continue;
        }

        // Batch without explicit episode range: inspect internal nzb_release_files first.
        if is_batch {
            if !file_eps.is_empty() {
                for (f_season, raw_ep, abs_ep) in file_eps {
                    let season_entry = coverage.entry(f_season).or_default();
                    season_entry.has_season_pack = true;
                    let (slot_ep, raw_hint) =
                        map_raw_episode_to_season(f_season, raw_ep, abs_ep, &season_counts);
                    if raw_hint.is_some_and(|raw| raw != slot_ep) {
                        has_absolute_numbering = true;
                    }
                    let hit = season_entry.episodes.entry(slot_ep).or_default();
                    hit.pack_hits = hit.pack_hits.saturating_add(1);
                    if hit.raw_episode_number.is_none() && raw_hint.is_some() {
                        hit.raw_episode_number = raw_hint;
                    }
                    season_entry.max_seen_episode = season_entry.max_seen_episode.max(slot_ep);
                }
                continue;
            }

            let season_entry = coverage.entry(season_num).or_default();
            season_entry.has_season_pack = true;
            season_entry.full_season_pack = true;
            season_entry.full_season_pack_releases =
                season_entry.full_season_pack_releases.saturating_add(1);
            continue;
        }

        if is_special {
            if season_num > 0 {
                let season_entry = coverage.entry(season_num).or_default();
                let hit = season_entry.episodes.entry(1).or_default();
                hit.individual_hits = hit.individual_hits.saturating_add(1);
                season_entry.max_seen_episode = season_entry.max_seen_episode.max(1);
            } else {
                let season_entry = coverage.entry(0).or_default();
                season_entry.unnumbered_special_releases =
                    season_entry.unnumbered_special_releases.saturating_add(1);
            }
        }
    }

    // Ensure every regular season with releases appears in expected_by_season.
    for (&season_num, cov) in &coverage {
        if season_num <= 0 {
            continue;
        }
        let max_seen = u32::try_from(cov.max_seen_episode.max(0)).unwrap_or(0);
        expected_by_season
            .entry(season_num)
            .and_modify(|expected| {
                if max_seen > *expected {
                    *expected = max_seen;
                }
            })
            .or_insert(max_seen);
    }

    // Build sample missing codes in ascending season/episode order BEFORE display truncation.
    let mut sample_missing_codes = Vec::new();
    for (&season_num, &expected_count) in &expected_by_season {
        if season_num <= 0 || expected_count == 0 {
            continue;
        }
        let cov = coverage.get(&season_num);
        for ep in 1..=i32::try_from(expected_count).unwrap_or(i32::MAX) {
            if sample_missing_codes.len() >= MAX_SAMPLE_MISSING_CODES {
                break;
            }
            let covered = cov.is_some_and(|c| {
                c.full_season_pack
                    || c.episodes
                        .get(&ep)
                        .is_some_and(|h| h.individual_hits > 0 || h.pack_hits > 0)
            });
            if !covered {
                sample_missing_codes.push(format!("S{season_num:02}E{ep:02}"));
            }
        }
    }

    let mut regular_seasons = Vec::new();
    let mut overall_covered = 0u32;
    let mut overall_individual = 0u32;
    let mut overall_expected = 0u32;
    let mut overall_has_pack = false;

    for (&season_num, &expected_count) in expected_by_season.iter().rev() {
        if season_num <= 0 {
            continue;
        }
        let cov = coverage.get(&season_num);
        let has_season_pack = cov.is_some_and(|c| c.has_season_pack);
        let full_season_pack = cov.is_some_and(|c| c.full_season_pack);
        let full_pack_releases = cov.map_or(0, |c| c.full_season_pack_releases);

        let mut individual_count = 0u32;
        let mut pack_only_count = 0u32;
        let mut episodes = Vec::with_capacity(expected_count.min(MAX_DISPLAY_SLOTS) as usize);

        let exp_i32 = i32::try_from(expected_count).unwrap_or(i32::MAX);
        for ep in 1..=exp_i32 {
            let hit = cov.and_then(|c| c.episodes.get(&ep));
            let individual_hits = hit.map_or(0, |h| h.individual_hits);
            let pack_hits = hit.map_or(0, |h| h.pack_hits);
            let state = if individual_hits > 0 {
                individual_count = individual_count.saturating_add(1);
                "covered"
            } else if pack_hits > 0 || full_season_pack {
                pack_only_count = pack_only_count.saturating_add(1);
                "season_pack"
            } else {
                "missing"
            };

            if u32::try_from(ep).unwrap_or(u32::MAX) <= MAX_DISPLAY_SLOTS {
                episodes.push(EpisodeCompletenessSlot {
                    episode_number: ep,
                    raw_episode_number: hit.and_then(|h| h.raw_episode_number),
                    title: lookup_episode_title(
                        meta.episode_titles,
                        season_num,
                        primary_season,
                        ep,
                    ),
                    state: state.to_owned(),
                    release_count: individual_hits
                        .saturating_add(pack_hits)
                        .saturating_add(full_pack_releases),
                });
            }
        }

        let covered_count = individual_count.saturating_add(pack_only_count);
        let hidden_count = expected_count.saturating_sub(MAX_DISPLAY_SLOTS);
        let truncated = expected_count > MAX_DISPLAY_SLOTS;
        let status = if expected_count > 0 && individual_count >= expected_count {
            "complete"
        } else if expected_count > 0 && covered_count >= expected_count {
            "season_pack"
        } else {
            "missing"
        };

        overall_covered = overall_covered.saturating_add(covered_count);
        overall_individual = overall_individual.saturating_add(individual_count);
        overall_expected = overall_expected.saturating_add(expected_count);
        overall_has_pack = overall_has_pack || has_season_pack;

        regular_seasons.push(SeasonCompletenessRow {
            season_number: season_num,
            name: None,
            status: status.to_owned(),
            has_season_pack,
            covered_count,
            individual_count,
            pack_only_count,
            expected_count,
            hidden_count,
            truncated,
            episodes,
        });
    }

    // Append season 0 ("Especiais") at the end ONLY if there is >= 1 release mapped to it.
    if let Some(sp_cov) = coverage.get(&0) {
        let has_any = sp_cov.max_seen_episode > 0
            || sp_cov.full_season_pack
            || sp_cov.unnumbered_special_releases > 0;
        if has_any {
            let expected_count = if sp_cov.max_seen_episode > 0 {
                u32::try_from(sp_cov.max_seen_episode).unwrap_or(0)
            } else {
                sp_cov
                    .unnumbered_special_releases
                    .max(sp_cov.full_season_pack_releases)
            };
            let mut individual_count = 0u32;
            let mut pack_only_count = 0u32;
            let mut episodes = Vec::with_capacity(expected_count.min(MAX_DISPLAY_SLOTS) as usize);
            let exp_i32 = i32::try_from(expected_count).unwrap_or(i32::MAX);
            for ep in 1..=exp_i32 {
                let hit = sp_cov.episodes.get(&ep);
                let individual_hits = hit.map_or(0, |h| h.individual_hits);
                let pack_hits = hit.map_or(0, |h| h.pack_hits);
                let state = if individual_hits > 0
                    || (sp_cov.max_seen_episode == 0 && sp_cov.unnumbered_special_releases > 0)
                {
                    individual_count = individual_count.saturating_add(1);
                    "covered"
                } else if pack_hits > 0 || sp_cov.full_season_pack {
                    pack_only_count = pack_only_count.saturating_add(1);
                    "season_pack"
                } else {
                    "missing"
                };
                if u32::try_from(ep).unwrap_or(u32::MAX) <= MAX_DISPLAY_SLOTS {
                    episodes.push(EpisodeCompletenessSlot {
                        episode_number: ep,
                        raw_episode_number: hit.and_then(|h| h.raw_episode_number),
                        title: lookup_episode_title(meta.episode_titles, 0, primary_season, ep),
                        state: state.to_owned(),
                        release_count: if sp_cov.max_seen_episode == 0 {
                            1
                        } else {
                            individual_hits
                                .saturating_add(pack_hits)
                                .saturating_add(sp_cov.full_season_pack_releases)
                        },
                    });
                }
            }
            let covered_count = individual_count.saturating_add(pack_only_count);
            let hidden_count = expected_count.saturating_sub(MAX_DISPLAY_SLOTS);
            let status = if expected_count > 0 && individual_count >= expected_count {
                "complete"
            } else if expected_count > 0 && covered_count >= expected_count {
                "season_pack"
            } else {
                "missing"
            };
            regular_seasons.push(SeasonCompletenessRow {
                season_number: 0,
                name: Some("Especiais".to_owned()),
                status: status.to_owned(),
                has_season_pack: sp_cov.has_season_pack,
                covered_count,
                individual_count,
                pack_only_count,
                expected_count,
                hidden_count,
                truncated: expected_count > MAX_DISPLAY_SLOTS,
                episodes,
            });
        }
    }

    let completion_percent = if overall_expected == 0 {
        0
    } else {
        ((u64::from(overall_covered) * 100) / u64::from(overall_expected)).min(100) as u8
    };
    let missing_episodes = overall_expected.saturating_sub(overall_covered);
    let season_division_note = if !sibling_seasons.is_empty() {
        Some("Temporadas cadastradas em fichas separadas neste catálogo.".to_owned())
    } else if has_absolute_numbering {
        Some(
            "Numeração absoluta mapeada automaticamente para a temporada correspondente."
                .to_owned(),
        )
    } else if meta
        .format_kind
        .is_some_and(|f| f.eq_ignore_ascii_case("OVA"))
    {
        Some("Contagem baseada nos episódios registrados para este OVA.".to_owned())
    } else {
        None
    };

    ComputedCompleteness {
        response: TitleCompletenessResponse {
            title_group_id,
            is_episodic: true,
            total_loaded_releases,
            covered_episodes: overall_covered,
            expected_episodes: overall_expected,
            completion_percent,
            has_absolute_numbering,
            count_source: count_source.to_owned(),
            season_division_note,
            sibling_seasons,
            seasons: regular_seasons,
        },
        sample_missing_codes,
        individual_episodes: overall_individual,
        missing_episodes,
        has_season_pack: overall_has_pack,
    }
}

fn extract_tmdb_tv_id_from_links(links: &[String]) -> Option<u64> {
    for link in links {
        let low = link.to_ascii_lowercase();
        if let Some(pos) = low.find("themoviedb.org/tv/") {
            let rest = &low[pos + "themoviedb.org/tv/".len()..];
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(id) = digits.parse::<u64>()
                && id > 0
            {
                return Some(id);
            }
        }
    }
    None
}

fn missing_anime_counts(total: Option<i32>, aired: Option<i32>) -> bool {
    total.is_none() && aired.is_none()
}
fn missing_season_counts(counts: &serde_json::Value) -> bool {
    counts.as_object().is_none_or(serde_json::Map::is_empty)
}
async fn try_lazy_backfill_metadata(
    arc: &Arcadia,
    title_group_id: i32,
    external_links: &[String],
    existing: Option<&NzbTitleAnimeMetadataRow>,
) -> Option<NzbTitleAnimeMetadataRow> {
    let needs_anime =
        existing.is_none_or(|m| missing_anime_counts(m.total_episodes, m.aired_episodes));
    let mut updated = existing.cloned();

    if needs_anime
        && let Some(link) = external_links.iter().find(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("anidb.net/anime/")
                || low.contains("anilist.co/anime/")
                || low.contains("myanimelist.net/anime/")
        })
        && let Ok(resolved) = resolve_and_optionally_import_anime(arc, link, false, None).await
        && trustworthy(&resolved.confidence)
        && resolved.title_group_id == Some(title_group_id)
        && (resolved.episodes.is_some() || resolved.aired_episodes.is_some())
    {
        let ep_json = serde_json::to_value(&resolved.episode_titles)
            .unwrap_or_else(|_| serde_json::json!({}));
        if let Ok(saved) = arc
            .pool
            .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
                title_group_id,
                anidb_id: resolved.ids.anidb_id,
                anilist_id: resolved.ids.anilist_id,
                mal_id: resolved.ids.mal_id,
                tvdb_id: resolved.ids.tvdb_id,
                tmdb_id: resolved.ids.tmdb_id,
                imdb_id: resolved.ids.imdb_id,
                format_kind: Some(resolved.format_kind),
                mal_score: resolved.mal_score,
                anidb_score: resolved.anidb_score,
                studio_name: resolved.studios.first().cloned(),
                total_episodes: resolved.episodes,
                aired_episodes: resolved.aired_episodes,
                primary_season: resolved.ids.tvdb_season,
                season_episode_counts: serde_json::json!({}),
                episode_titles: ep_json,
            })
            .await
        {
            updated = Some(saved);
        }
    }

    let still_no_season_counts = updated
        .as_ref()
        .is_none_or(|m| missing_season_counts(&m.season_episode_counts.0));
    if still_no_season_counts
        && arc.api.tmdb_api_key.is_some()
        && let Some(tmdb_id) = updated
            .as_ref()
            .and_then(|m| m.tmdb_id.as_deref())
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| extract_tmdb_tv_id_from_links(external_links))
        && let Some(season_counts) = fetch_tmdb_tv_season_counts(arc, tmdb_id).await
        && let Ok(saved) = arc
            .pool
            .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
                title_group_id,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                tvdb_id: None,
                tmdb_id: Some(tmdb_id.to_string()),
                imdb_id: None,
                format_kind: None,
                mal_score: None,
                anidb_score: None,
                studio_name: None,
                total_episodes: None,
                aired_episodes: None,
                primary_season: None,
                season_episode_counts: season_counts,
                episode_titles: serde_json::json!({}),
            })
            .await
    {
        updated = Some(saved);
    }

    updated
}

#[utoipa::path(
    get,
    operation_id = "Get TitleGroup episode completeness matrix",
    tag = "NZB",
    path = "/api/nzb/title-groups/{title_group_id}/completeness",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Per-season and per-episode completeness breakdown", body = TitleCompletenessResponse))
)]
pub async fn get_title_group_completeness(
    path: Path<i32>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<HttpResponse> {
    let title_group_id = path.into_inner();
    let (content_type, external_links) = arc.pool.coverage_title(title_group_id).await?;
    let existing_meta = arc.pool.get_title_anime_metadata(title_group_id).await?;
    let is_episodic = is_episodic_title(
        &content_type,
        existing_meta
            .as_ref()
            .and_then(|m| m.format_kind.as_deref()),
    );

    let releases = arc
        .pool
        .list_approved_releases_for_completeness(title_group_id)
        .await?;

    if !is_episodic {
        let computed = compute_title_completeness(
            title_group_id,
            false,
            CompletenessMeta {
                total_episodes: None,
                aired_episodes: None,
                primary_season: None,
                season_episode_counts: None,
                episode_titles: None,
                format_kind: existing_meta
                    .as_ref()
                    .and_then(|m| m.format_kind.as_deref()),
            },
            &releases,
            &HashMap::new(),
            Vec::new(),
        );
        return Ok(HttpResponse::Ok().json(computed.response));
    }

    // Keep local coverage available while a provider is slow or a refresh is in progress.
    let meta = if let Some(_guard) = arc.completeness.try_refresh(title_group_id) {
        tokio::time::timeout(
            std::time::Duration::from_millis(2500),
            try_lazy_backfill_metadata(
                &arc,
                title_group_id,
                &external_links,
                existing_meta.as_ref(),
            ),
        )
        .await
        .unwrap_or(existing_meta)
    } else {
        existing_meta
    };

    let batch_ids: Vec<i64> = releases
        .iter()
        .filter(|r| r.is_batch || (r.episode.is_none() && r.file_count > 1))
        .map(|r| r.id)
        .collect();
    let batch_file_rows = arc
        .pool
        .list_batch_file_subjects_for_completeness(&batch_ids)
        .await?;
    let mut batch_files_by_release: HashMap<i64, Vec<NzbBatchFileSubjectRow>> = HashMap::new();
    for row in batch_file_rows {
        batch_files_by_release
            .entry(row.nzb_release_id)
            .or_default()
            .push(row);
    }

    let sibling_rows = arc
        .pool
        .list_sibling_season_title_groups(title_group_id)
        .await?;
    let sibling_seasons: Vec<TitleSiblingSeasonLink> = sibling_rows
        .into_iter()
        .map(|s| TitleSiblingSeasonLink {
            title_group_id: s.title_group_id,
            season_number: s.primary_season.unwrap_or(1),
            title: s.title,
        })
        .collect();

    let computed = compute_title_completeness(
        title_group_id,
        true,
        CompletenessMeta {
            total_episodes: meta.as_ref().and_then(|m| m.total_episodes),
            aired_episodes: meta.as_ref().and_then(|m| m.aired_episodes),
            primary_season: meta.as_ref().and_then(|m| m.primary_season),
            season_episode_counts: meta.as_ref().map(|m| &m.season_episode_counts.0),
            episode_titles: meta.as_ref().map(|m| &m.episode_titles.0),
            format_kind: meta.as_ref().and_then(|m| m.format_kind.as_deref()),
        },
        &releases,
        &batch_files_by_release,
        sibling_seasons,
    );

    Ok(HttpResponse::Ok().json(computed.response))
}

#[utoipa::path(
    get,
    operation_id = "List incomplete episodic titles and pack-only catalog gaps",
    tag = "NZB",
    path = "/api/nzb/catalog-gaps",
    params(NzbCatalogGapsQuery),
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Incomplete titles and pack-only gaps across the NZB catalog", body = NzbCatalogGapsResponse))
)]
pub async fn get_catalog_gaps(
    query: Query<NzbCatalogGapsQuery>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<HttpResponse> {
    let kind_filter = match query
        .kind
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        None | Some("") | Some("all") => "all",
        Some("missing_episode") => "missing_episode",
        Some("pack_only") => "pack_only",
        Some(_) => {
            return Err(Error::NzbInvalid(
                "invalid kind filter; expected all, missing_episode, or pack_only".to_owned(),
            ));
        }
    };
    let q_lower = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);
    let limit = usize::try_from(query.limit.unwrap_or(48).clamp(1, 100)).unwrap_or(48);

    // One sorted, user-independent snapshot per API instance. Never cache failures.
    let snapshot = {
        let mut cache = arc.completeness.gaps.lock().await;
        if let Some(snapshot) = cache.as_ref().filter(|v| v.fresh()) {
            if snapshot.built.elapsed() >= std::time::Duration::from_secs(4)
                && let Ok(guard) = arc.completeness.gap_rebuild.clone().try_lock_owned()
            {
                let state = arc.clone();
                let previous = snapshot.clone();
                actix_web::rt::spawn(async move {
                    let _guard = guard;
                    if let Ok(items) = build_catalog_gaps(&state).await {
                        let mut current = state.completeness.gaps.lock().await;
                        if current
                            .as_ref()
                            .is_some_and(|v| std::sync::Arc::ptr_eq(v, &previous))
                        {
                            *current = Some(std::sync::Arc::new(GapSnapshot {
                                built: std::time::Instant::now(),
                                items,
                            }));
                        }
                    }
                });
            }
            snapshot.clone()
        } else {
            let items = build_catalog_gaps(&arc).await?;
            let snapshot = std::sync::Arc::new(GapSnapshot {
                built: std::time::Instant::now(),
                items,
            });
            *cache = Some(snapshot.clone());
            snapshot
        }
    };
    let result = snapshot.page(
        kind_filter,
        q_lower.as_deref(),
        query.offset.unwrap_or_default() as usize,
        limit,
    );
    Ok(HttpResponse::Ok().json(result))
}

#[derive(Default)]
pub(crate) struct CompletenessState {
    pub(super) cards: tokio::sync::Mutex<Option<super::discovery::Catalog>>,
    gap_rebuild: std::sync::Arc<tokio::sync::Mutex<()>>,
    gaps: tokio::sync::Mutex<Option<std::sync::Arc<GapSnapshot>>>,
    refreshing: std::sync::Mutex<BTreeSet<i32>>,
}
struct RefreshGuard<'a>(&'a CompletenessState, i32);
impl Drop for RefreshGuard<'_> {
    fn drop(&mut self) {
        self.0
            .refreshing
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.1);
    }
}
impl CompletenessState {
    fn try_refresh(&self, id: i32) -> Option<RefreshGuard<'_>> {
        let mut ids = self.refreshing.lock().unwrap_or_else(|e| e.into_inner());
        if ids.len() >= 8 || !ids.insert(id) {
            return None;
        }
        Some(RefreshGuard(self, id))
    }
}
struct GapSnapshot {
    built: std::time::Instant,
    items: Vec<NzbCatalogGapItem>,
}
impl GapSnapshot {
    fn fresh(&self) -> bool {
        self.built.elapsed() < std::time::Duration::from_secs(8)
    }
    fn page(
        &self,
        kind: &str,
        q: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> NzbCatalogGapsResponse {
        let mut total_incomplete = 0;
        let mut items = Vec::with_capacity(limit);
        for item in &self.items {
            if (kind == "missing_episode" && item.missing_episodes == 0)
                || (kind == "pack_only" && item.missing_episodes != 0)
                || q.is_some_and(|term| !item.title.to_ascii_lowercase().contains(term))
            {
                continue;
            }
            if total_incomplete >= offset && items.len() < limit {
                items.push(item.clone());
            }
            total_incomplete += 1;
        }
        NzbCatalogGapsResponse {
            total_incomplete,
            items,
        }
    }
}

async fn build_catalog_gaps(arc: &Arcadia) -> Result<Vec<NzbCatalogGapItem>> {
    let titles = arc.pool.list_episodic_catalog_titles_for_gaps().await?;
    let all_releases = arc
        .pool
        .list_all_approved_episodic_releases_for_gaps()
        .await?;

    let mut releases_by_tg: HashMap<i32, Vec<NzbCompletenessReleaseRow>> = HashMap::new();
    let mut batch_ids = Vec::new();
    for rel in all_releases {
        if rel.is_batch || (rel.episode.is_none() && rel.file_count > 1) {
            batch_ids.push(rel.id);
        }
        if let Some(tg_id) = rel.title_group_id {
            releases_by_tg.entry(tg_id).or_default().push(rel);
        }
    }

    let batch_file_rows = arc
        .pool
        .list_batch_file_subjects_for_completeness(&batch_ids)
        .await?;
    let mut batch_files_by_release: HashMap<i64, Vec<NzbBatchFileSubjectRow>> = HashMap::new();
    for row in batch_file_rows {
        batch_files_by_release
            .entry(row.nzb_release_id)
            .or_default()
            .push(row);
    }

    let mut items = Vec::new();
    for t in titles {
        let tg_releases = releases_by_tg
            .get(&t.title_group_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let computed = compute_title_completeness(
            t.title_group_id,
            true,
            CompletenessMeta {
                total_episodes: t.total_episodes,
                aired_episodes: t.aired_episodes,
                primary_season: t.primary_season,
                season_episode_counts: t.season_episode_counts.as_ref().map(|j| &j.0),
                episode_titles: None,
                format_kind: t.format_kind.as_deref(),
            },
            tg_releases,
            &batch_files_by_release,
            Vec::new(),
        );

        let expected = computed.response.expected_episodes;
        let covered = computed.response.covered_episodes;
        let individual = computed.individual_episodes;
        let missing = computed.missing_episodes;
        let has_pack = computed.has_season_pack;

        let is_missing = missing > 0;
        let is_pack_only = !is_missing && expected > 0 && individual < expected && has_pack;
        if !is_missing && !is_pack_only {
            continue;
        }

        let format_kind = t.format_kind.unwrap_or_else(|| "TV".to_owned());
        items.push(NzbCatalogGapItem {
            title_group_id: t.title_group_id,
            title: t.title,
            cover_url: t.cover_url,
            year: t.year,
            format_kind,
            nzb_count: t.nzb_count,
            covered_episodes: covered,
            individual_episodes: individual,
            expected_episodes: expected,
            missing_episodes: missing,
            completion_percent: computed.response.completion_percent,
            has_season_pack: has_pack,
            status: if is_missing {
                "missing".to_owned()
            } else {
                "season_pack".to_owned()
            },
            sample_missing_codes: computed.sample_missing_codes,
        });
    }

    items.sort_by(|a, b| {
        b.missing_episodes
            .cmp(&a.missing_episodes)
            .then_with(|| a.completion_percent.cmp(&b.completion_percent))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.title_group_id.cmp(&b.title_group_id))
    });

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_rel(
        id: i64,
        release_name: &str,
        season: Option<i16>,
        episode: Option<i16>,
        episode_end: Option<i16>,
        absolute_episode: Option<i16>,
        is_batch: bool,
    ) -> NzbCompletenessReleaseRow {
        NzbCompletenessReleaseRow {
            id,
            title_group_id: Some(1),
            release_name: release_name.to_owned(),
            season,
            episode,
            episode_end,
            absolute_episode,
            special_kind: None,
            is_batch,
            file_count: 1,
        }
    }

    #[test]
    fn incomplete_batch_fields_do_not_invent_full_seasons() {
        for (name, start, files, expected) in [
            ("Series.S01E03-E06.1080p", None, vec![], 4),
            ("Series.Batch", Some(1), vec![1, 2, 3, 4, 5, 6], 6),
        ] {
            let rows = files
                .into_iter()
                .map(|n| NzbBatchFileSubjectRow {
                    nzb_release_id: 1,
                    subject: format!("Series S01E{n:02}.mkv"),
                    filename: None,
                })
                .collect();
            let result = compute_title_completeness(
                1,
                true,
                CompletenessMeta {
                    total_episodes: Some(12),
                    aired_episodes: None,
                    primary_season: Some(1),
                    season_episode_counts: None,
                    episode_titles: None,
                    format_kind: Some("TV"),
                },
                &[mk_rel(1, name, Some(1), start, None, None, true)],
                &HashMap::from([(1, rows)]),
                vec![],
            );
            assert_eq!(result.response.covered_episodes, expected, "{name}");
        }
    }
    #[test]
    fn single_season_with_partial_batch_and_file_level_pack() {
        let releases = vec![
            mk_rel(
                1,
                "Sulmar.S01E01.1080p",
                Some(1),
                Some(1),
                None,
                None,
                false,
            ),
            mk_rel(
                2,
                "Sulmar.S01E02.1080p",
                Some(1),
                Some(2),
                None,
                None,
                false,
            ),
            mk_rel(
                3,
                "Sulmar.S01E03-E04.Batch",
                Some(1),
                Some(3),
                Some(4),
                None,
                true,
            ),
            mk_rel(4, "Sulmar.S01.Extra.Batch", Some(1), None, None, None, true),
        ];
        let mut batch_files = HashMap::new();
        batch_files.insert(
            4,
            vec![NzbBatchFileSubjectRow {
                nzb_release_id: 4,
                subject: "Sulmar S01E05 [1080p].mkv".to_owned(),
                filename: Some("Sulmar S01E05 [1080p].mkv".to_owned()),
            }],
        );
        let computed = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: Some(6),
                aired_episodes: None,
                primary_season: Some(1),
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases,
            &batch_files,
            Vec::new(),
        );
        assert_eq!(computed.response.count_source, "official");
        assert_eq!(computed.response.covered_episodes, 5);
        assert_eq!(computed.response.expected_episodes, 6);
        assert_eq!(computed.response.completion_percent, 83);
        assert_eq!(computed.sample_missing_codes, vec!["S01E06".to_owned()]);
        let s1 = &computed.response.seasons[0];
        assert_eq!(s1.status, "missing");
        assert!(s1.has_season_pack);
        assert_eq!(s1.individual_count, 2);
        assert_eq!(s1.pack_only_count, 3);
        assert_eq!(s1.covered_count, 5);
        let states: Vec<&str> = s1.episodes.iter().map(|e| e.state.as_str()).collect();
        assert_eq!(
            states,
            vec![
                "covered",
                "covered",
                "season_pack",
                "season_pack",
                "season_pack",
                "missing"
            ]
        );
    }

    #[test]
    fn full_season_pack_marks_season_pack_status() {
        let releases = vec![mk_rel(
            10,
            "Sulmar.S01.Complete.Batch",
            Some(1),
            None,
            None,
            None,
            true,
        )];
        let computed = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: Some(4),
                aired_episodes: None,
                primary_season: Some(1),
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases,
            &HashMap::new(),
            Vec::new(),
        );
        assert_eq!(computed.response.covered_episodes, 4);
        assert_eq!(computed.response.expected_episodes, 4);
        assert_eq!(computed.response.completion_percent, 100);
        assert_eq!(computed.individual_episodes, 0);
        let s1 = &computed.response.seasons[0];
        assert_eq!(s1.status, "season_pack");
        assert!(s1.has_season_pack);
        assert_eq!(s1.pack_only_count, 4);
        assert!(s1.episodes.iter().all(|e| e.state == "season_pack"));
    }

    #[test]
    fn ongoing_over_200_episodes_truncates_slots_and_preserves_counts() {
        let releases: Vec<NzbCompletenessReleaseRow> = (1..=205)
            .map(|ep| {
                mk_rel(
                    i64::from(ep),
                    &format!("Sulmar.S01E{ep:03}.1080p"),
                    Some(1),
                    Some(ep),
                    None,
                    None,
                    false,
                )
            })
            .collect();
        let computed = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: None,
                aired_episodes: Some(250),
                primary_season: Some(1),
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases,
            &HashMap::new(),
            Vec::new(),
        );
        assert_eq!(computed.response.count_source, "aired");
        assert_eq!(computed.response.covered_episodes, 205);
        assert_eq!(computed.response.expected_episodes, 250);
        let s1 = &computed.response.seasons[0];
        assert_eq!(s1.episodes.len(), 200);
        assert!(s1.truncated);
        assert_eq!(s1.hidden_count, 50);
        assert_eq!(s1.individual_count, 205);
        assert_eq!(s1.expected_count, 250);
        assert_eq!(computed.sample_missing_codes[0], "S01E206");
    }

    #[test]
    fn absolute_numbering_maps_to_season_slot_and_sets_flag() {
        let season_counts = serde_json::json!({ "1": 28, "2": 10 });
        let releases = vec![mk_rel(
            1,
            "[Sub] Sulmar S2 - 29 (1080p)",
            Some(2),
            Some(29),
            None,
            Some(29),
            false,
        )];
        let computed = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: None,
                aired_episodes: None,
                primary_season: Some(2),
                season_episode_counts: Some(&season_counts),
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases,
            &HashMap::new(),
            Vec::new(),
        );
        assert!(computed.response.has_absolute_numbering);
        assert_eq!(computed.response.count_source, "tmdb");
        let s2 = &computed.response.seasons[0];
        assert_eq!(s2.season_number, 2);
        assert_eq!(s2.covered_count, 1);
        assert_eq!(s2.expected_count, 10);
        assert_eq!(s2.episodes[0].episode_number, 1);
        assert_eq!(s2.episodes[0].raw_episode_number, Some(29));
        assert_eq!(s2.episodes[0].state, "covered");
    }

    #[test]
    fn season_zero_especiais_excluded_from_overall_and_ordered_last() {
        let mut sp = mk_rel(
            3,
            "Sulmar.S00E01.OVA.1080p",
            Some(0),
            Some(1),
            None,
            None,
            false,
        );
        sp.special_kind = Some("special".to_owned());
        let releases_with_sp = vec![
            mk_rel(
                1,
                "Sulmar.S01E01.1080p",
                Some(1),
                Some(1),
                None,
                None,
                false,
            ),
            mk_rel(
                2,
                "Sulmar.S01E02.1080p",
                Some(1),
                Some(2),
                None,
                None,
                false,
            ),
            sp,
        ];
        let computed = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: Some(2),
                aired_episodes: None,
                primary_season: Some(1),
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases_with_sp,
            &HashMap::new(),
            Vec::new(),
        );
        assert_eq!(computed.response.covered_episodes, 2);
        assert_eq!(computed.response.expected_episodes, 2);
        assert_eq!(computed.response.completion_percent, 100);
        assert_eq!(computed.response.seasons.len(), 2);
        assert_eq!(computed.response.seasons[0].season_number, 1);
        assert_eq!(computed.response.seasons[1].season_number, 0);
        assert_eq!(
            computed.response.seasons[1].name.as_deref(),
            Some("Especiais")
        );

        let without_sp = compute_title_completeness(
            1,
            true,
            CompletenessMeta {
                total_episodes: Some(2),
                aired_episodes: None,
                primary_season: Some(1),
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("TV"),
            },
            &releases_with_sp[..2],
            &HashMap::new(),
            Vec::new(),
        );
        assert_eq!(without_sp.response.seasons.len(), 1);
        assert_eq!(without_sp.response.seasons[0].season_number, 1);
    }

    #[test]
    fn standalone_special_title_counts_unnumbered_special_as_covered() {
        let mut sp = mk_rel(
            71,
            "One.Piece.Fan.Letter.SPECIAL.1080p.BluRay.HEVC.Dual-Audio.PT-BR-Arcadia",
            None,
            None,
            None,
            None,
            false,
        );
        sp.special_kind = Some("special".to_owned());
        let computed = compute_title_completeness(
            25,
            true,
            CompletenessMeta {
                total_episodes: Some(1),
                aired_episodes: None,
                primary_season: None,
                season_episode_counts: None,
                episode_titles: None,
                format_kind: Some("Especial"),
            },
            &[sp],
            &HashMap::new(),
            Vec::new(),
        );
        assert_eq!(computed.response.covered_episodes, 1);
        assert_eq!(computed.response.expected_episodes, 1);
        assert_eq!(computed.response.completion_percent, 100);
        assert_eq!(computed.missing_episodes, 0);
        assert!(computed.sample_missing_codes.is_empty());
        assert_eq!(computed.response.seasons.len(), 1);
        assert_eq!(computed.response.seasons[0].season_number, 1);
        assert_eq!(computed.response.seasons[0].status, "complete");
    }
}

#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn refresh_is_bounded_and_released_on_cancel() {
        let state = CompletenessState::default();
        let guards: Vec<_> = (0..8).filter_map(|i| state.try_refresh(i)).collect();
        assert_eq!(guards.len(), 8);
        assert!(state.try_refresh(9).is_none());
        drop(guards);
        let guard = state.try_refresh(9);
        assert!(guard.is_some());
        assert!(state.try_refresh(9).is_none());
        drop(guard);
        assert!(state.try_refresh(9).is_some());
    }
    #[test]
    fn retry_missing_provider_independently() {
        assert!(!missing_anime_counts(Some(12), None));
        assert!(missing_season_counts(&serde_json::json!({})));
        assert!(missing_anime_counts(None, None));
        assert!(!missing_season_counts(&serde_json::json!({"1":12})));
    }
    #[test]
    fn preserve_overlapping_local_numbers() {
        let counts = BTreeMap::from([(1, 12), (2, 24)]);
        for n in 1..=24 {
            assert_eq!(map_raw_episode_to_season(2, n, None, &counts), (n, None));
        }
        assert_eq!(
            map_raw_episode_to_season(2, 13, Some(13), &counts),
            (1, Some(13))
        );
    }
}
