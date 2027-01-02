use std::collections::HashMap;

use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json, Path, Query},
};
use arcadia_common::{
    error::{Error, Result},
    nzb::{fold_styled_unicode, is_valid_title_alias, parse_release_name},
};
use arcadia_storage::models::{
    collage::{CollageCategory, EditedCollage, UserCreatedCollage},
    nzb::{NzbMalCatalogMatchRow, NzbTitleAnimeMetadataRow, UpsertNzbTitleAnimeMetadata},
    user::UserPermission,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::{
        anime_hub_service::{
            ResolvedAnimeMetadata, affiliate_studios_if_missing, format_kind_label_pt,
            resolve_and_optionally_import_anime, trustworthy,
        },
        mal_service::{
            MalAnimeMetadata, MalRankingKind, fetch_mal_anime_by_id, fetch_mal_top_ranking,
            mal_metadata_to_user_title_group, parse_mal_id,
        },
    },
};

#[derive(Debug, Default, Deserialize, IntoParams, ToSchema)]
pub struct MalTopQuery {
    /// Ranking category: `special` (default), `all`, `tv`, `movie`, `ova`, `bypopularity`.
    pub kind: Option<String>,
    /// Number of ranked entries to return (`1..=25`, default `18`).
    pub limit: Option<usize>,
    /// Bypass the 6-hour in-memory ranking cache when `true`.
    pub refresh: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MalTopItem {
    pub mal_id: i64,
    pub anilist_id: Option<i64>,
    pub rank: usize,
    pub title: String,
    pub title_english: Option<String>,
    pub title_japanese: Option<String>,
    pub synonyms: Vec<String>,
    pub media_type: String,
    pub episodes: Option<i32>,
    pub score: Option<f64>,
    pub year: Option<i32>,
    pub synopsis: String,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub studios: Vec<String>,
    pub genres: Vec<String>,
    pub mal_url: String,
    pub title_group_id: Option<i32>,
    pub available_nzbs: i64,
    pub has_dual_audio: bool,
    pub has_ptbr_subs: bool,
    pub top_source: Option<String>,
    pub top_resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MalTopResponse {
    pub kind: String,
    pub provider: String,
    pub source_url: String,
    #[schema(value_type = String, format = DateTime)]
    pub cached_at: DateTime<Utc>,
    pub total_items: usize,
    pub covered_items: usize,
    pub items: Vec<MalTopItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ImportMalAnimeRequest {
    /// MyAnimeList URL (`https://myanimelist.net/anime/60022`) or numeric ID (`60022`).
    pub mal_id: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ImportMalAnimeResponse {
    pub title_group_id: i32,
    pub created: bool,
    pub mal_id: i64,
    pub anilist_id: Option<i64>,
    pub anidb_id: Option<String>,
    pub title: String,
    pub aliases: Vec<String>,
    pub media_type: String,
    pub episodes: Option<i32>,
    pub score: Option<f64>,
    pub year: Option<i32>,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub studios: Vec<String>,
    pub mal_url: String,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct SyncMalCollageRequest {
    pub kind: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SyncMalCollageResponse {
    pub collage_id: i64,
    pub collage_name: String,
    pub kind: String,
    pub total_entries: usize,
    pub covered_entries: usize,
    pub imported_titles: usize,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResolveAnimeRequest {
    /// AniDB / AniList / MyAnimeList URL or ID, OR a raw/broken `.nzb` release filename.
    pub query: String,
    /// When `true` (default), creates or updates the corresponding Arcadia `TitleGroup`.
    #[serde(default = "default_true")]
    pub import_to_catalog: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ReconcileAnimeResponse {
    pub scanned_releases: usize,
    pub updated_releases: usize,
    pub linked_releases: usize,
    pub updated_title_groups: usize,
}

async fn ensure_mal_title_group(
    arc: &Arcadia,
    item: &MalAnimeMetadata,
    user_id: i32,
) -> Result<(i32, bool)> {
    let mut existing_tg = arc
        .pool
        .does_title_group_with_link_exist(&item.mal_url)
        .await?;
    if existing_tg.is_none()
        && let Some(anilist_id) = item.anilist_id
    {
        let anilist_url = format!("https://anilist.co/anime/{anilist_id}");
        existing_tg = arc
            .pool
            .does_title_group_with_link_exist(&anilist_url)
            .await?;
    }

    let (tg_id, created) = match existing_tg {
        Some(id) => (id, false),
        None => {
            let mut form = mal_metadata_to_user_title_group(item);
            let raw_tags = form.tags.clone();
            form.tags = arc.pool.resolve_tag_names(&form.tags).await?;
            for tag in raw_tags {
                if !form.tags.contains(&tag) {
                    form.tags.push(tag);
                }
            }
            let created_tg = arc.pool.create_title_group(&form, user_id).await?;
            (created_tg.id, true)
        }
    };

    affiliate_studios_if_missing(arc, tg_id, &item.studios, user_id).await;
    let _ = arc
        .pool
        .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
            title_group_id: tg_id,
            anidb_id: None,
            anilist_id: item.anilist_id.map(|v| v.to_string()),
            mal_id: Some(item.mal_id.to_string()),
            tvdb_id: None,
            tmdb_id: None,
            imdb_id: None,
            format_kind: Some(format_kind_label_pt(Some(&item.media_type))),
            mal_score: item.score,
            anidb_score: None,
            studio_name: item.studios.first().cloned(),
            total_episodes: item.episodes,
            aired_episodes: None,
            primary_season: None,
            season_episode_counts: serde_json::json!({}),
            episode_titles: serde_json::json!({}),
        })
        .await;

    Ok((tg_id, created))
}

#[utoipa::path(
    get,
    operation_id = "Get MyAnimeList top anime with Arcadia NZB coverage",
    tag = "NZB",
    path = "/api/nzb/anime/mal/top",
    params(MalTopQuery),
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "MyAnimeList ranking enriched with local NZB coverage", body = MalTopResponse))
)]
pub async fn get_mal_top(
    query: Query<MalTopQuery>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<HttpResponse> {
    let kind = MalRankingKind::from_query_param(query.kind.as_deref())?;
    let limit = query.limit.unwrap_or(18).clamp(1, 25);
    let force_refresh = query.refresh.unwrap_or(false);

    let ranking = fetch_mal_top_ranking(&arc, kind, limit, force_refresh).await?;
    let mal_ids: Vec<String> = ranking.items.iter().map(|i| i.mal_id.to_string()).collect();
    let mal_urls: Vec<String> = ranking.items.iter().map(|i| i.mal_url.clone()).collect();
    let matches = arc
        .pool
        .match_mal_entries_in_catalog(&mal_ids, &mal_urls)
        .await?;
    let by_mal: HashMap<String, NzbMalCatalogMatchRow> = matches
        .into_iter()
        .map(|row| (row.mal_id.clone(), row))
        .collect();

    let mut covered_items = 0usize;
    let items: Vec<MalTopItem> = ranking
        .items
        .iter()
        .map(|entry| {
            let key = entry.mal_id.to_string();
            let matched = by_mal.get(&key);
            let available_nzbs = matched.map_or(0, |m| m.nzb_count);
            if available_nzbs > 0 {
                covered_items = covered_items.saturating_add(1);
            }
            MalTopItem {
                mal_id: entry.mal_id,
                anilist_id: entry.anilist_id,
                rank: entry.rank,
                title: entry.title.clone(),
                title_english: entry.title_english.clone(),
                title_japanese: entry.title_japanese.clone(),
                synonyms: entry.synonyms.clone(),
                media_type: entry.media_type.clone(),
                episodes: entry.episodes,
                score: entry.score,
                year: entry.year,
                synopsis: entry.synopsis.clone(),
                cover_url: entry.cover_url.clone(),
                banner_url: entry.banner_url.clone(),
                studios: entry.studios.clone(),
                genres: entry.genres.clone(),
                mal_url: entry.mal_url.clone(),
                title_group_id: matched.and_then(|m| m.title_group_id),
                available_nzbs,
                has_dual_audio: matched.is_some_and(|m| m.has_dual_audio),
                has_ptbr_subs: matched.is_some_and(|m| m.has_ptbr_subs),
                top_source: matched.and_then(|m| m.top_source.clone()),
                top_resolution: matched.and_then(|m| m.top_resolution.clone()),
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(MalTopResponse {
        kind: kind.as_str().to_owned(),
        provider: ranking.provider.clone(),
        source_url: kind.mal_source_url().to_owned(),
        cached_at: ranking.cached_at,
        total_items: items.len(),
        covered_items,
        items,
    }))
}

#[utoipa::path(
    post,
    operation_id = "Import MyAnimeList anime into Arcadia catalog",
    tag = "NZB",
    path = "/api/nzb/anime/mal/import",
    request_body = ImportMalAnimeRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Imported or matched TitleGroup for MyAnimeList anime", body = ImportMalAnimeResponse))
)]
pub async fn import_mal_anime(
    body: Json<ImportMalAnimeRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    let can_upload = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::UploadNzb)
        .await?;
    let can_edit_tg = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::EditTitleGroup)
        .await?;
    if !can_upload && !can_edit_tg {
        arc.pool
            .require_permission(user.sub, &UserPermission::UploadNzb, req.path())
            .await?;
    }

    let Some(mal_id) = parse_mal_id(&body.mal_id) else {
        return Err(Error::NzbInvalid(
            "invalid MyAnimeList anime URL or numeric ID".to_owned(),
        ));
    };

    let item = fetch_mal_anime_by_id(&arc, mal_id).await?;
    let tg_preview = mal_metadata_to_user_title_group(&item);
    let (title_group_id, created) = ensure_mal_title_group(&arc, &item, user.sub).await?;

    // Best-effort cross-enrichment with AniDB/AniList IDs if the hub cache is reachable
    let anidb_id = resolve_and_optionally_import_anime(
        &arc,
        &format!("https://myanimelist.net/anime/{mal_id}"),
        true,
        Some(user.sub),
    )
    .await
    .ok()
    .and_then(|r| r.ids.anidb_id);

    if created {
        arc.home_page_cache.invalidate_title_group_sections();
    }

    Ok(HttpResponse::Ok().json(ImportMalAnimeResponse {
        title_group_id,
        created,
        mal_id: item.mal_id,
        anilist_id: item.anilist_id,
        anidb_id,
        title: item.title,
        aliases: tg_preview.name_aliases,
        media_type: item.media_type,
        episodes: item.episodes,
        score: item.score,
        year: item.year,
        cover_url: item.cover_url,
        banner_url: item.banner_url,
        studios: item.studios,
        mal_url: item.mal_url,
    }))
}

#[utoipa::path(
    post,
    operation_id = "Sync MyAnimeList ranking into an official Arcadia collage",
    tag = "NZB",
    path = "/api/nzb/anime/mal/sync-collage",
    request_body = SyncMalCollageRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Synced official MyAnimeList collage", body = SyncMalCollageResponse))
)]
pub async fn sync_mal_collage(
    body: Json<SyncMalCollageRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    let can_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;
    let can_edit_collage = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::EditCollage)
        .await?;
    if !can_mod && !can_edit_collage {
        arc.pool
            .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
            .await?;
    }

    let kind = MalRankingKind::from_query_param(body.kind.as_deref())?;
    let limit = body.limit.unwrap_or(12).clamp(1, 24);
    let ranking = fetch_mal_top_ranking(&arc, kind, limit, false).await?;

    let collage_name = kind.collage_title().to_owned();
    let cover = ranking
        .items
        .iter()
        .find_map(|i| i.banner_url.clone().or_else(|| i.cover_url.clone()));
    let description = format!(
        "Coleção oficial sincronizada com o ranking {} ({}). Reúne os títulos mais bem avaliados da comunidade com cruzamento automático de releases NZB na Arcadia.",
        collage_name,
        kind.mal_source_url()
    );
    let tags = vec![
        "anime".to_owned(),
        "myanimelist".to_owned(),
        kind.as_str().to_owned(),
        "ranking".to_owned(),
    ];

    let collage_id = match arc
        .pool
        .find_collage_id_by_exact_name(&collage_name)
        .await?
    {
        Some(existing_id) => {
            arc.pool
                .update_collage(&EditedCollage {
                    id: existing_id,
                    name: collage_name.clone(),
                    cover,
                    description,
                    tags,
                    category: CollageCategory::StaffPicks,
                })
                .await?;
            existing_id
        }
        None => {
            let created = arc
                .pool
                .create_collage(
                    &UserCreatedCollage {
                        name: collage_name.clone(),
                        cover,
                        description,
                        tags,
                        category: CollageCategory::StaffPicks,
                    },
                    user.sub,
                )
                .await?;
            created.id
        }
    };

    let mut imported_titles = 0usize;
    let mut collage_entries = Vec::with_capacity(ranking.items.len());
    for entry in &ranking.items {
        let (tg_id, created) = ensure_mal_title_group(&arc, entry, user.sub).await?;
        if created {
            imported_titles = imported_titles.saturating_add(1);
        }
        let score_part = entry
            .score
            .map_or_else(|| "MAL".to_owned(), |s| format!("★ {s:.2} MAL"));
        let studio_part = entry
            .studios
            .first()
            .cloned()
            .unwrap_or_else(|| entry.media_type.clone());
        let year_part = entry.year.map_or_else(String::new, |y| format!(" ({y})"));
        let note = format!("#{} · {score_part} · {studio_part}{year_part}", entry.rank);
        collage_entries.push((tg_id, note));
    }

    arc.pool
        .upsert_mal_collage_entries(collage_id, user.sub, &collage_entries)
        .await?;

    let mal_ids: Vec<String> = ranking.items.iter().map(|i| i.mal_id.to_string()).collect();
    let mal_urls: Vec<String> = ranking.items.iter().map(|i| i.mal_url.clone()).collect();
    let matches = arc
        .pool
        .match_mal_entries_in_catalog(&mal_ids, &mal_urls)
        .await?;
    let covered_entries = matches.iter().filter(|m| m.nzb_count > 0).count();

    arc.home_page_cache.invalidate_title_group_sections();

    Ok(HttpResponse::Ok().json(SyncMalCollageResponse {
        collage_id,
        collage_name,
        kind: kind.as_str().to_owned(),
        total_entries: collage_entries.len(),
        covered_entries,
        imported_titles,
    }))
}

#[utoipa::path(
    post,
    operation_id = "Resolve anime metadata and broken release names across AniDB, AniList and MyAnimeList",
    tag = "NZB",
    path = "/api/nzb/anime/resolve",
    request_body = ResolveAnimeRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Unified resolved anime metadata and cross-platform IDs", body = ResolvedAnimeMetadata))
)]
pub async fn resolve_anime(
    body: Json<ResolveAnimeRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    if body.import_to_catalog {
        let can_upload = arc
            .pool
            .user_has_permission(user.sub, &UserPermission::UploadNzb)
            .await?;
        let can_edit_tg = arc
            .pool
            .user_has_permission(user.sub, &UserPermission::EditTitleGroup)
            .await?;
        if !can_upload && !can_edit_tg {
            arc.pool
                .require_permission(user.sub, &UserPermission::UploadNzb, req.path())
                .await?;
        }
    }

    let resolved = resolve_and_optionally_import_anime(
        &arc,
        &body.query,
        body.import_to_catalog,
        Some(user.sub),
    )
    .await?;
    Ok(HttpResponse::Ok().json(resolved))
}

#[utoipa::path(
    get,
    operation_id = "Get enriched AniDB, AniList and MyAnimeList metadata for a TitleGroup",
    tag = "NZB",
    path = "/api/nzb/anime/metadata/{title_group_id}",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Enriched anime metadata and episode titles", body = Option<NzbTitleAnimeMetadataRow>))
)]
pub async fn get_title_anime_metadata(
    path: Path<i32>,
    arc: Data<Arcadia>,
    _user: Authdata,
) -> Result<HttpResponse> {
    let tg_id = path.into_inner();
    if let Some(existing) = arc.pool.get_title_anime_metadata(tg_id).await? {
        return Ok(HttpResponse::Ok().json(Some(existing)));
    }

    // Lazy backfill from TitleGroup external_links if present
    if let Ok(tg) = arc.pool.find_title_group(tg_id).await
        && let Some(link) = tg.external_links.iter().find(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("anidb.net/anime/")
                || low.contains("anilist.co/anime/")
                || low.contains("myanimelist.net/anime/")
        })
        && let Ok(resolved) = resolve_and_optionally_import_anime(&arc, link, false, None).await
        && trustworthy(&resolved.confidence)
        && resolved.title_group_id == Some(tg_id)
    {
        let ep_json = serde_json::to_value(&resolved.episode_titles)
            .unwrap_or_else(|_| serde_json::json!({}));
        if let Ok(saved) = arc
            .pool
            .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
                title_group_id: tg_id,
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
            return Ok(HttpResponse::Ok().json(Some(saved)));
        }
    }

    Ok(HttpResponse::Ok().json(Option::<NzbTitleAnimeMetadataRow>::None))
}

#[utoipa::path(
    post,
    operation_id = "Reconcile broken anime release names, TitleGroup links and AniDB/AniList/MAL IDs",
    tag = "NZB",
    path = "/api/nzb/anime/reconcile",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Summary of repaired anime titles and cross-linked NZB releases", body = ReconcileAnimeResponse))
)]
pub async fn reconcile_anime_catalog(
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;

    let mut updated_title_groups = 0usize;
    let tg_rows = arc.pool.list_anime_title_groups_for_reconcile().await?;
    for tg in tg_rows {
        let seed_query = tg
            .external_links
            .iter()
            .find(|l| {
                let low = l.to_ascii_lowercase();
                low.contains("anidb.net/anime/")
                    || low.contains("anilist.co/anime/")
                    || low.contains("myanimelist.net/anime/")
            })
            .cloned()
            .unwrap_or_else(|| tg.name.clone());

        let mut cleaned_aliases: Vec<String> = tg
            .name_aliases
            .iter()
            .map(|a| fold_styled_unicode(a.trim()))
            .filter(|a| is_valid_title_alias(a) && !a.eq_ignore_ascii_case(&tg.name))
            .collect();
        let mut merged_links = tg.external_links.clone();

        if let Ok(resolved) =
            resolve_and_optionally_import_anime(&arc, &seed_query, false, Some(user.sub)).await
            && trustworthy(&resolved.confidence)
            && resolved.title_group_id == Some(tg.id)
        {
            for alias in &resolved.aliases {
                if is_valid_title_alias(alias)
                    && !alias.eq_ignore_ascii_case(&tg.name)
                    && !cleaned_aliases
                        .iter()
                        .any(|e| e.eq_ignore_ascii_case(alias))
                    && cleaned_aliases.len() < 20
                {
                    cleaned_aliases.push(alias.clone());
                }
            }
            let mut canonical_first = resolved.external_links.clone();
            for old in &merged_links {
                if !old.trim().is_empty() && !canonical_first.iter().any(|c| c == old) {
                    canonical_first.push(old.clone());
                }
            }
            merged_links = canonical_first;

            if !tg.has_affiliated_artists {
                affiliate_studios_if_missing(&arc, tg.id, &resolved.studios, user.sub).await;
            }
            let ep_json = serde_json::to_value(&resolved.episode_titles)
                .unwrap_or_else(|_| serde_json::json!({}));
            arc.pool
                .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
                    title_group_id: tg.id,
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
                .await?;
        }

        if cleaned_aliases != tg.name_aliases || merged_links != tg.external_links {
            arc.pool
                .update_title_group_aliases_and_links(tg.id, &cleaned_aliases, &merged_links)
                .await?;
            updated_title_groups = updated_title_groups.saturating_add(1);
        }
    }

    let candidates = arc.pool.list_anime_releases_for_reconcile().await?;
    let scanned_releases = candidates.len();
    let mut updated_releases = 0usize;
    let mut linked_releases = 0usize;

    for rel in candidates {
        let reparsed = parse_release_name(&rel.release_name);
        let reparsed_season = reparsed.season.and_then(|v| i16::try_from(v).ok());
        let reparsed_ep = reparsed.episode.and_then(|v| i16::try_from(v).ok());

        // Only fill compatible gaps in the legacy batch route. Corrections require individual review.
        let hint = rel
            .anidb_id
            .as_ref()
            .map(|v| format!("anidb:{v}"))
            .or_else(|| rel.anilist_id.as_ref().map(|v| format!("anilist:{v}")))
            .or_else(|| rel.mal_id.as_ref().map(|v| format!("mal:{v}")))
            .unwrap_or_else(|| rel.release_name.clone());
        let Ok(found) =
            resolve_and_optionally_import_anime(&arc, &hint, false, Some(user.sub)).await
        else {
            continue;
        };
        if !trustworthy(&found.confidence)
            || (reparsed_season.or(rel.season).is_some_and(|n| n > 1)
                && found.ids.tvdb_season.is_none())
            || reparsed_season
                .or(rel.season)
                .zip(found.ids.tvdb_season)
                .is_some_and(|(a, b)| a != b)
            || reparsed_season.zip(rel.season).is_some_and(|(a, b)| a != b)
            || reparsed_ep.zip(rel.episode).is_some_and(|(a, b)| a != b)
            || rel
                .title_group_id
                .zip(found.title_group_id)
                .is_some_and(|(a, b)| a != b)
            || [
                (&rel.anidb_id, &found.ids.anidb_id),
                (&rel.anilist_id, &found.ids.anilist_id),
                (&rel.mal_id, &found.ids.mal_id),
            ]
            .iter()
            .any(|(a, b)| a.is_some() && a != b)
        {
            continue;
        }
        let target_tg = if rel.title_group_id.is_none() {
            found.title_group_id
        } else {
            None
        };
        let best_clean = Some(found.canonical_title.as_str());
        let next_anidb = found.ids.anidb_id.as_deref();
        let next_anilist = found.ids.anilist_id.as_deref();
        let next_mal = found.ids.mal_id.as_deref();
        let next_tvdb = found.ids.tvdb_id.as_deref();
        let next_tmdb = found.ids.tmdb_id.as_deref();
        let next_imdb = found.ids.imdb_id.as_deref();
        let changed = best_clean != rel.clean_title.as_deref()
            || target_tg.is_some()
            || (rel.anidb_id.is_none() && next_anidb.is_some())
            || (rel.anilist_id.is_none() && next_anilist.is_some())
            || (rel.mal_id.is_none() && next_mal.is_some())
            || (rel.tvdb_id.is_none() && next_tvdb.is_some())
            || (rel.tmdb_id.is_none() && next_tmdb.is_some())
            || (rel.imdb_id.is_none() && next_imdb.is_some());

        if changed {
            let prior = arc.pool.anime_review_state(rel.id).await?;
            let mut proposed = prior.clone();
            if let Some(clean) = best_clean {
                *proposed.get_mut("clean_title").ok_or(Error::NzbNotFound)? =
                    serde_json::json!(clean);
            }
            for (k, v) in [
                ("anidb_id", next_anidb),
                ("anilist_id", next_anilist),
                ("mal_id", next_mal),
                ("tvdb_id", next_tvdb),
                ("tmdb_id", next_tmdb),
                ("imdb_id", next_imdb),
            ] {
                if prior.get(k).is_none_or(serde_json::Value::is_null) {
                    *proposed.get_mut(k).ok_or(Error::NzbNotFound)? = serde_json::json!(v);
                }
            }
            if prior
                .get("title_group_id")
                .is_none_or(serde_json::Value::is_null)
            {
                *proposed
                    .get_mut("title_group_id")
                    .ok_or(Error::NzbNotFound)? = serde_json::json!(target_tg);
            }
            if prior.get("season").is_none_or(serde_json::Value::is_null) {
                *proposed.get_mut("season").ok_or(Error::NzbNotFound)? =
                    serde_json::json!(reparsed_season);
            }
            if prior.get("episode").is_none_or(serde_json::Value::is_null) {
                *proposed.get_mut("episode").ok_or(Error::NzbNotFound)? =
                    serde_json::json!(reparsed_ep);
            }
            if proposed == prior {
                continue;
            }
            arc.pool
                .save_anime_review(rel.id, user.sub, &prior, &proposed, None)
                .await?;
            updated_releases = updated_releases.saturating_add(1);
            if target_tg.is_some() {
                linked_releases = linked_releases.saturating_add(1);
            }
        }
    }

    arc.home_page_cache.invalidate_title_group_sections();

    Ok(HttpResponse::Ok().json(ReconcileAnimeResponse {
        scanned_releases,
        updated_releases,
        linked_releases,
        updated_title_groups,
    }))
}
