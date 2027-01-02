use std::{
    collections::{BTreeMap, HashMap},
    io::Read,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

use arcadia_common::{
    error::{Error, Result},
    nzb::{
        SpecialKind, fold_styled_unicode, is_valid_title_alias, normalize_anime_lookup_key,
        parse_release_name,
    },
};
use arcadia_storage::models::{
    artist::{ArtistRole, UserCreatedAffiliatedArtist, UserCreatedArtist},
    nzb::UpsertNzbTitleAnimeMetadata,
    title_group::{ContentType, UserCreatedTitleGroup},
};
use chrono::NaiveDate;
use flate2::read::GzDecoder;
use parking_lot::Mutex;
use quick_xml::{Reader, events::Event};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    Arcadia,
    handlers::external_db::get_anilist_data::parse_anilist_id,
    services::mal_service::{fetch_mal_anime_by_id, parse_mal_id},
};

const DEFAULT_ANIDB_TITLES_MIRROR: &str =
    "https://raw.githubusercontent.com/Anime-Lists/anime-lists/master/animetitles.xml";
const FALLBACK_ANIDB_TITLES_GZ: &str = "https://anidb.net/api/anime-titles.xml.gz";
const DEFAULT_FRIBB_ANIME_LISTS_URL: &str =
    "https://raw.githubusercontent.com/Fribb/anime-lists/master/anime-list-mini.json";
const DEFAULT_ANIDB_HTTP_API_URL: &str = "http://api.anidb.net:9001/httpapi";
const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";

const INDEX_CACHE_TTL: Duration = Duration::from_secs(24 * 3600);
const ANIDB_MIN_INTERVAL: Duration = Duration::from_millis(2500);
const ANIDB_BAN_COOLDOWN: Duration = Duration::from_secs(12 * 3600);
const MAX_DUMP_UNCOMPRESSED_BYTES: u64 = 32 * 1024 * 1024;

const ANILIST_QUERY_BY_ID: &str = r#"
query ($id: Int!) {
  Media(id: $id, type: ANIME) {
    id
    idMal
    format
    status
    episodes
    nextAiringEpisode { episode }
    averageScore
    meanScore
    siteUrl
    title { romaji english native }
    synonyms
    description(asHtml: false)
    genres
    coverImage { extraLarge large }
    bannerImage
    startDate { year month day }
    studios(isMain: true) { nodes { name } }
    streamingEpisodes { title }
  }
}
"#;

const ANILIST_QUERY_BY_MAL: &str = r#"
query ($malId: Int!) {
  Media(idMal: $malId, type: ANIME) {
    id
    idMal
    format
    status
    episodes
    nextAiringEpisode { episode }
    averageScore
    meanScore
    siteUrl
    title { romaji english native }
    synonyms
    description(asHtml: false)
    genres
    coverImage { extraLarge large }
    bannerImage
    startDate { year month day }
    studios(isMain: true) { nodes { name } }
    streamingEpisodes { title }
  }
}
"#;

const ANILIST_QUERY_BY_SEARCH: &str = r#"
query ($search: String!) {
  Media(search: $search, type: ANIME) {
    id
    idMal
    format
    status
    episodes
    nextAiringEpisode { episode }
    averageScore
    meanScore
    siteUrl
    title { romaji english native }
    synonyms
    description(asHtml: false)
    genres
    coverImage { extraLarge large }
    bannerImage
    startDate { year month day }
    studios(isMain: true) { nodes { name } }
    streamingEpisodes { title }
  }
}
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnimeProviderInput {
    AniDb(i64),
    AniList(i64),
    Mal(i64),
    NameOrRelease(String),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct AnimeCrossIds {
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub kitsu_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub tvdb_season: Option<i16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResolvedAnimeMetadata {
    pub candidate_anidb_ids: Vec<i64>,
    pub confidence: String,
    pub matched_by: String,
    pub parsed_clean_title: String,
    pub canonical_title: String,
    pub display_title_pt: Option<String>,
    pub title_english: Option<String>,
    pub title_japanese: Option<String>,
    pub aliases: Vec<String>,
    pub synopsis: String,
    pub format_kind: String,
    pub episodes: Option<i32>,
    pub aired_episodes: Option<i32>,
    pub year: Option<i32>,
    pub release_date: Option<String>,
    pub only_year_known: bool,
    pub mal_score: Option<f64>,
    pub anidb_score: Option<f64>,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub studios: Vec<String>,
    pub tags: Vec<String>,
    pub external_links: Vec<String>,
    pub ids: AnimeCrossIds,
    pub episode_titles: BTreeMap<String, String>,
    pub parsed_season: Option<i16>,
    pub parsed_episode: Option<i16>,
    pub title_group_id: Option<i32>,
    pub created_title_group: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AniDbTitleRecord {
    pub aid: i64,
    pub main_title: Option<String>,
    pub pt_br_title: Option<String>,
    pub en_title: Option<String>,
    pub ja_title: Option<String>,
    pub short_titles: Vec<String>,
    pub synonyms: Vec<String>,
}

#[derive(Default)]
struct AniDbTitleIndex {
    by_aid: HashMap<i64, AniDbTitleRecord>,
    by_norm_key: HashMap<String, Vec<(i64, u8)>>,
}

#[derive(Debug, Clone, Default)]
struct CrossMapRecord {
    anidb_id: Option<i64>,
    anilist_id: Option<i64>,
    mal_id: Option<i64>,
    kitsu_id: Option<i64>,
    tvdb_id: Option<i64>,
    tmdb_id: Option<String>,
    imdb_id: Option<String>,
    media_type: Option<String>,
    tvdb_season: Option<i16>,
}

#[derive(Default)]
struct AnimeCrossMap {
    records: Vec<CrossMapRecord>,
    by_anidb: HashMap<i64, usize>,
    by_anilist: HashMap<i64, usize>,
    by_mal: HashMap<i64, usize>,
}

#[derive(Debug, Clone)]
struct AniDbLiveDetail {
    media_type: Option<String>,
    episodes: Option<i32>,
    start_date: Option<String>,
    description: Option<String>,
    picture_url: Option<String>,
    rating: Option<f64>,
    studios: Vec<String>,
    titles: Vec<String>,
    episode_titles: BTreeMap<String, String>,
}

// Only the public time range leaves the server. No account or watchlist identifiers.
pub async fn broadcast_day(arc: &Arcadia, day: NaiveDate) -> Option<serde_json::Value> {
    let start = day.and_hms_opt(3, 0, 0)?.and_utc().timestamp();
    let now = chrono::Utc::now().timestamp();
    if start.abs_diff(now) > 32 * 86400 {
        return None;
    }
    let mut cache = arc.anime_hub.broadcast_cache.lock().await;
    cache.retain(|_, (_, at)| at.elapsed() < Duration::from_secs(900));
    if let Some((value, _)) = cache.get(&day) {
        return Some(value.clone());
    }
    let custom = arc
        .api
        .anilist_graphql_url
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if custom.is_none() && any_mock_endpoint_configured(arc) {
        return None;
    }
    let result=arc.http_client.post(custom.unwrap_or(ANILIST_GRAPHQL_URL))
      .timeout(Duration::from_millis(2400))
      .json(&serde_json::json!({"query":"query($a:Int,$b:Int){ Page(page:1,perPage:50){pageInfo{hasNextPage} airingSchedules(airingAt_greater:$a,airingAt_lesser:$b,sort:TIME){airingAt episode mediaId media {isAdult title {romaji english} bannerImage coverImage {large}}}}}","variables":{"a":start-1,"b":start+86400}}))
      .send().await.ok()?.error_for_status().ok()?.json::<serde_json::Value>().await.ok()?;
    let page = result.pointer("/data/Page")?;
    let mut rows = page.get("airingSchedules")?.as_array()?.clone();
    rows.retain(|v| {
        v.pointer("/media/isAdult")
            .and_then(serde_json::Value::as_bool)
            == Some(false)
            && v.get("mediaId")
                .and_then(serde_json::Value::as_u64)
                .is_some()
            && v.get("episode")
                .and_then(serde_json::Value::as_u64)
                .is_some()
            && v.get("airingAt")
                .and_then(serde_json::Value::as_i64)
                .is_some_and(|t| (start..start + 86400).contains(&t))
    });
    let more = page.pointer("/pageInfo/hasNextPage")?.as_bool()?;
    let value = serde_json::json!({"rows":rows,"more":more});
    cache.insert(day, (value.clone(), Instant::now()));
    Some(value)
}

pub struct AnimeHubState {
    broadcast_cache: tokio::sync::Mutex<HashMap<NaiveDate, (serde_json::Value, Instant)>>,
    titles_cache: Mutex<Option<(Arc<AniDbTitleIndex>, Instant)>>,
    cross_cache: Mutex<Option<(Arc<AnimeCrossMap>, Instant)>>,
    anidb_detail_cache: Mutex<HashMap<i64, (Arc<AniDbLiveDetail>, Instant)>>,
    anilist_cache: Mutex<HashMap<String, (AniListUnifiedMedia, Instant)>>,
    anidb_banned_until: Mutex<Option<Instant>>,
    anidb_throttle: tokio::sync::Mutex<Option<Instant>>,
}

impl Default for AnimeHubState {
    fn default() -> Self {
        Self {
            titles_cache: Mutex::new(None),
            cross_cache: Mutex::new(None),
            anidb_detail_cache: Mutex::new(HashMap::new()),
            broadcast_cache: Default::default(),
            anilist_cache: Mutex::new(HashMap::new()),
            anidb_banned_until: Mutex::new(None),
            anidb_throttle: tokio::sync::Mutex::new(None),
        }
    }
}

impl AnimeHubState {
    pub fn has_warm_cache_or_custom_endpoints(&self, arc: &Arcadia) -> bool {
        self.titles_cache.lock().is_some()
            || self.cross_cache.lock().is_some()
            || arc.api.anidb_titles_url.is_some()
            || arc.api.anime_lists_url.is_some()
    }
}

fn any_mock_endpoint_configured(arc: &Arcadia) -> bool {
    arc.api.anidb_titles_url.is_some()
        || arc.api.anime_lists_url.is_some()
        || arc.api.anidb_http_base_url.is_some()
        || arc.api.anilist_graphql_url.is_some()
        || arc.api.jikan_base_url.is_some()
}

/// Parses an AniDB numeric ID, `a18846` / `aid:18846` shorthand, or `https://anidb.net/anime/18846` URL.
pub fn parse_anidb_id(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if let Ok(id) = trimmed.parse::<i64>() {
        return (id > 0).then_some(id);
    }
    let lower = trimmed.to_ascii_lowercase();
    for prefix in ["anidb:", "aid:", "a"] {
        if let Some(rest) = lower.strip_prefix(prefix)
            && !rest.is_empty()
            && rest.chars().all(|c| c.is_ascii_digit())
            && let Ok(id) = rest.parse::<i64>()
            && id > 0
        {
            return Some(id);
        }
    }
    let parsed = reqwest::Url::parse(trimmed).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host != "anidb.net" && host != "www.anidb.net" {
        return None;
    }
    for (k, v) in parsed.query_pairs() {
        if k.eq_ignore_ascii_case("aid")
            && let Ok(id) = v.parse::<i64>()
            && id > 0
        {
            return Some(id);
        }
    }
    let mut segments = parsed.path_segments()?;
    let first = segments.next()?;
    if first.eq_ignore_ascii_case("anime") {
        let second = segments.next()?;
        return second.parse::<i64>().ok().filter(|&id| id > 0);
    }
    if let Some(rest) = first.strip_prefix('a').or_else(|| first.strip_prefix('A'))
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return rest.parse::<i64>().ok().filter(|&id| id > 0);
    }
    None
}

/// Classifies an arbitrary user input into an explicit provider ID or a raw release/title query.
pub fn classify_anime_input(input: &str) -> AnimeProviderInput {
    let trimmed = input.trim();
    let lower = trimmed.to_ascii_lowercase();
    if (lower.contains("anidb.net")
        || lower.starts_with("anidb:")
        || lower.starts_with("aid:")
        || (lower.starts_with('a')
            && lower.len() >= 2
            && lower
                .get(1..)
                .is_some_and(|r| r.chars().all(|c| c.is_ascii_digit()))))
        && let Some(id) = parse_anidb_id(trimmed)
    {
        return AnimeProviderInput::AniDb(id);
    }
    if lower.contains("anilist.co") || lower.starts_with("anilist:") {
        let clean = lower.strip_prefix("anilist:").unwrap_or(trimmed);
        if let Some(id) = parse_anilist_id(clean) {
            return AnimeProviderInput::AniList(id);
        }
    }
    if lower.contains("myanimelist.net") || lower.starts_with("mal:") {
        let clean = lower.strip_prefix("mal:").unwrap_or(trimmed);
        if let Some(id) = parse_mal_id(clean) {
            return AnimeProviderInput::Mal(id);
        }
    }
    if trimmed.chars().all(|c| c.is_ascii_digit())
        && let Ok(id) = trimmed.parse::<i64>()
        && id > 0
    {
        return AnimeProviderInput::Mal(id);
    }
    AnimeProviderInput::NameOrRelease(trimmed.to_owned())
}

pub fn normalize_anime_tags_pt(raw_genres: &[String], format_kind: &str) -> Vec<String> {
    let mut tags = vec!["anime".to_owned()];
    match format_kind.to_ascii_lowercase().as_str() {
        "especial" | "special" => tags.push("especial".to_owned()),
        "ova" => tags.push("ova".to_owned()),
        "ona" => tags.push("ona".to_owned()),
        "filme" | "movie" => tags.push("filme".to_owned()),
        _ => {}
    }
    for g in raw_genres {
        let mapped = match g.trim().to_ascii_lowercase().as_str() {
            "action" | "acao" | "ação" => Some("acao"),
            "adventure" | "aventura" => Some("aventura"),
            "fantasy" | "fantasia" => Some("fantasia"),
            "comedy" | "comedia" | "comédia" => Some("comedia"),
            "drama" => Some("drama"),
            "supernatural" | "sobrenatural" => Some("sobrenatural"),
            "sports" | "sport" | "esporte" => Some("esporte"),
            "mystery" | "thriller" | "psychological" | "misterio" | "mistério" => Some("misterio"),
            "sci-fi" | "science fiction" | "scifi" => Some("ficcao.cientifica"),
            "romance" => Some("romance"),
            "slice of life" => Some("cotidiano"),
            "horror" => Some("terror"),
            "mecha" => Some("mecha"),
            "music" => Some("musica"),
            _ => None,
        };
        if let Some(tag) = mapped {
            tags.push(tag.to_owned());
        }
    }
    tags.sort();
    tags.dedup();
    tags
}

pub fn format_kind_label_pt(raw: Option<&str>) -> String {
    match raw.unwrap_or("TV").trim().to_ascii_lowercase().as_str() {
        "special" | "tv_special" | "especial" => "Especial".to_owned(),
        "ova" | "oad" => "OVA".to_owned(),
        "ona" => "ONA".to_owned(),
        "movie" | "filme" => "Filme".to_owned(),
        _ => "TV".to_owned(),
    }
}

pub fn build_canonical_external_links(ids: &AnimeCrossIds, is_movie: bool) -> Vec<String> {
    let mut links = Vec::new();
    if let Some(ref aid) = ids.anidb_id {
        links.push(format!("https://anidb.net/anime/{aid}"));
    }
    if let Some(ref al) = ids.anilist_id {
        links.push(format!("https://anilist.co/anime/{al}"));
    }
    if let Some(ref mal) = ids.mal_id {
        links.push(format!("https://myanimelist.net/anime/{mal}"));
    }
    if let Some(ref tmdb) = ids.tmdb_id {
        let path = if tmdb.contains('/') {
            tmdb.clone()
        } else if is_movie {
            format!("movie/{tmdb}")
        } else {
            format!("tv/{tmdb}")
        };
        links.push(format!("https://www.themoviedb.org/{path}"));
    }
    if let Some(ref imdb) = ids.imdb_id {
        let clean = if imdb.starts_with("tt") {
            imdb.clone()
        } else {
            format!("tt{imdb}")
        };
        links.push(format!("https://www.imdb.com/title/{clean}"));
    }
    links
}

fn decompress_if_gzip_bounded(raw: &[u8]) -> Result<Vec<u8>> {
    if raw.get(..2) == Some(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        GzDecoder::new(raw)
            .take(MAX_DUMP_UNCOMPRESSED_BYTES)
            .read_to_end(&mut out)
            .map_err(|e| Error::IntegrationFailed(format!("gzip decode error: {e}")))?;
        Ok(out)
    } else {
        Ok(raw.to_vec())
    }
}

fn parse_anidb_titles_xml_bytes(xml_bytes: &[u8]) -> Result<AniDbTitleIndex> {
    let mut reader = Reader::from_reader(xml_bytes);
    reader.config_mut().trim_text(true);

    let mut by_aid: HashMap<i64, AniDbTitleRecord> = HashMap::new();
    let mut by_norm_key: HashMap<String, Vec<(i64, u8)>> = HashMap::new();

    let mut current_record: Option<AniDbTitleRecord> = None;
    let mut current_title_meta: Option<(String, String)> = None;
    let mut current_text = String::new();
    let mut buf = Vec::new();

    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|e| Error::IntegrationFailed(format!("AniDB titles XML error: {e}")))?;
        match event {
            Event::Eof => break,
            Event::Start(e) => match e.name().as_ref() {
                "anime" => {
                    let mut aid = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "aid"
                            && let Ok(parsed) = attr.value.as_ref().trim().parse::<i64>()
                            && parsed > 0
                        {
                            aid = Some(parsed);
                        }
                    }
                    current_record = aid.map(|id| AniDbTitleRecord {
                        aid: id,
                        ..AniDbTitleRecord::default()
                    });
                }
                "title" if current_record.is_some() => {
                    let mut t_type = String::new();
                    let mut lang = String::new();
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == "type" {
                            t_type = attr.value.as_ref().to_owned();
                        } else if attr.key.as_ref().ends_with("lang") {
                            lang = attr.value.as_ref().to_owned();
                        }
                    }
                    current_title_meta = Some((t_type, lang));
                    current_text.clear();
                }
                _ => {}
            },
            Event::Text(t) => {
                if current_title_meta.is_some() {
                    current_text.push_str(t.as_ref());
                }
            }
            Event::GeneralRef(r) => {
                if current_title_meta.is_some() {
                    match r.as_ref() {
                        "amp" => current_text.push('&'),
                        "lt" => current_text.push('<'),
                        "gt" => current_text.push('>'),
                        "quot" => current_text.push('"'),
                        "apos" => current_text.push('\''),
                        _ => {}
                    }
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "title" => {
                    if let (Some((t_type, lang)), Some(rec)) =
                        (current_title_meta.take(), current_record.as_mut())
                    {
                        let title = fold_styled_unicode(current_text.trim());
                        if is_valid_title_alias(&title) {
                            let lang_low = lang.to_ascii_lowercase();
                            let weight = match t_type.as_str() {
                                "main" => {
                                    rec.main_title = Some(title.clone());
                                    5
                                }
                                "official" => {
                                    if lang_low == "pt-br" || lang_low == "pt" {
                                        rec.pt_br_title = Some(title.clone());
                                        5
                                    } else if lang_low == "en" {
                                        rec.en_title = Some(title.clone());
                                        5
                                    } else if lang_low == "ja" {
                                        rec.ja_title = Some(title.clone());
                                        4
                                    } else {
                                        2
                                    }
                                }
                                "short" => {
                                    if title.chars().count() >= 4
                                        && !rec.short_titles.contains(&title)
                                    {
                                        rec.short_titles.push(title.clone());
                                        1
                                    } else {
                                        0
                                    }
                                }
                                _ => {
                                    if matches!(
                                        lang_low.as_str(),
                                        "x-jat" | "en" | "pt-br" | "pt" | "ja"
                                    ) && !rec.synonyms.contains(&title)
                                    {
                                        rec.synonyms.push(title.clone());
                                        3
                                    } else {
                                        0
                                    }
                                }
                            };
                            if weight > 0 {
                                let norm = normalize_anime_lookup_key(&title);
                                if norm.len() >= 2 {
                                    let list = by_norm_key.entry(norm).or_default();
                                    if let Some(existing) =
                                        list.iter_mut().find(|(aid, _)| *aid == rec.aid)
                                    {
                                        existing.1 = existing.1.max(weight);
                                    } else if list.len() < 16 {
                                        list.push((rec.aid, weight));
                                    }
                                }
                            }
                        }
                    }
                    current_text.clear();
                }
                "anime" => {
                    if let Some(rec) = current_record.take() {
                        by_aid.insert(rec.aid, rec);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        buf.clear();
    }

    Ok(AniDbTitleIndex {
        by_aid,
        by_norm_key,
    })
}

#[derive(Deserialize)]
struct RawFribbEntry {
    #[serde(rename = "type")]
    media_type: Option<String>,
    anidb_id: Option<i64>,
    anilist_id: Option<i64>,
    mal_id: Option<i64>,
    kitsu_id: Option<i64>,
    tvdb_id: Option<i64>,
    themoviedb_id: Option<serde_json::Value>,
    imdb_id: Option<serde_json::Value>,
    season: Option<RawFribbSeason>,
}

#[derive(Deserialize)]
struct RawFribbSeason {
    tvdb: Option<i16>,
}

fn extract_tmdb_value(val: Option<&serde_json::Value>) -> Option<(String, bool)> {
    let v = val?;
    match v {
        serde_json::Value::Number(n) => n
            .as_i64()
            .filter(|&id| id > 0)
            .map(|id| (id.to_string(), false)),
        serde_json::Value::String(s) if !s.trim().is_empty() => {
            let trimmed = s.trim();
            let is_movie = trimmed.starts_with("movie/");
            let digits = trimmed
                .split(['/', '-', '?'])
                .find(|seg| !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()))?;
            Some((digits.to_owned(), is_movie))
        }
        serde_json::Value::Object(map) => {
            if let Some(m) = map.get("movie").and_then(serde_json::Value::as_i64)
                && m > 0
            {
                return Some((m.to_string(), true));
            }
            if let Some(tv) = map.get("tv").and_then(serde_json::Value::as_i64)
                && tv > 0
            {
                return Some((tv.to_string(), false));
            }
            None
        }
        _ => None,
    }
}

fn extract_imdb_value(val: Option<&serde_json::Value>) -> Option<String> {
    let v = val?;
    match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        serde_json::Value::Array(arr) => arr
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::trim)
            .find(|s| !s.is_empty())
            .map(str::to_owned),
        _ => None,
    }
}

fn parse_fribb_cross_map(json_bytes: &[u8]) -> Result<AnimeCrossMap> {
    let raw_entries: Vec<RawFribbEntry> = serde_json::from_slice(json_bytes)
        .map_err(|e| Error::IntegrationFailed(format!("anime-lists JSON parse error: {e}")))?;

    let mut map = AnimeCrossMap {
        records: Vec::with_capacity(raw_entries.len()),
        by_anidb: HashMap::new(),
        by_anilist: HashMap::new(),
        by_mal: HashMap::new(),
    };

    for raw in raw_entries {
        let tmdb_extracted = extract_tmdb_value(raw.themoviedb_id.as_ref());
        let rec = CrossMapRecord {
            anidb_id: raw.anidb_id.filter(|&v| v > 0),
            anilist_id: raw.anilist_id.filter(|&v| v > 0),
            mal_id: raw.mal_id.filter(|&v| v > 0),
            kitsu_id: raw.kitsu_id.filter(|&v| v > 0),
            tvdb_id: raw.tvdb_id.filter(|&v| v > 0),
            tmdb_id: tmdb_extracted.map(|(id, _)| id),
            imdb_id: extract_imdb_value(raw.imdb_id.as_ref()),
            media_type: raw.media_type,
            tvdb_season: raw.season.and_then(|s| s.tvdb),
        };
        let idx = map.records.len();
        if let Some(id) = rec.anidb_id {
            map.by_anidb.entry(id).or_insert(idx);
        }
        if let Some(id) = rec.anilist_id {
            map.by_anilist.entry(id).or_insert(idx);
        }
        if let Some(id) = rec.mal_id {
            map.by_mal.entry(id).or_insert(idx);
        }
        map.records.push(rec);
    }

    Ok(map)
}

fn cache_file_path(arc: &Arcadia, filename: &str) -> Option<PathBuf> {
    let dir = arc
        .api
        .anime_cache_dir
        .as_deref()
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("arcadia-anime-cache"));
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(filename))
}

fn read_fresh_disk_cache(path: &PathBuf) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let age = SystemTime::now().duration_since(modified).ok()?;
    if age < INDEX_CACHE_TTL {
        std::fs::read(path).ok()
    } else {
        None
    }
}

async fn load_anidb_titles_index(arc: &Arcadia) -> Result<Arc<AniDbTitleIndex>> {
    {
        let guard = arc.anime_hub.titles_cache.lock();
        if let Some((idx, at)) = guard.as_ref()
            && at.elapsed() < INDEX_CACHE_TTL
        {
            return Ok(Arc::clone(idx));
        }
    }

    let custom_url = arc
        .api
        .anidb_titles_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if custom_url.is_none() && any_mock_endpoint_configured(arc) {
        return Ok(Arc::new(AniDbTitleIndex::default()));
    }
    let disk_path = if custom_url.is_none() {
        cache_file_path(arc, "animetitles-v2.xml")
    } else {
        None
    };

    let xml_bytes = if let Some(ref p) = disk_path
        && let Some(cached) = read_fresh_disk_cache(p)
    {
        cached
    } else {
        let urls: Vec<&str> = match custom_url {
            Some(u) => vec![u],
            None => vec![DEFAULT_ANIDB_TITLES_MIRROR, FALLBACK_ANIDB_TITLES_GZ],
        };
        let mut downloaded = None;
        for url in urls {
            if let Ok(resp) = arc.http_client.get(url).send().await
                && resp.status().is_success()
                && let Ok(bytes) = resp.bytes().await
                && let Ok(decoded) = decompress_if_gzip_bounded(&bytes)
            {
                downloaded = Some(decoded);
                break;
            }
        }
        let data = downloaded.ok_or_else(|| {
            Error::IntegrationFailed("could not download AniDB anime-titles dump".to_owned())
        })?;
        if let Some(ref p) = disk_path {
            let _ = std::fs::write(p, &data);
        }
        data
    };

    let parsed = tokio::task::spawn_blocking(move || parse_anidb_titles_xml_bytes(&xml_bytes))
        .await
        .map_err(|e| Error::IntegrationFailed(format!("AniDB titles parse join error: {e}")))??;

    let shared = Arc::new(parsed);
    *arc.anime_hub.titles_cache.lock() = Some((Arc::clone(&shared), Instant::now()));
    Ok(shared)
}

async fn load_cross_map(arc: &Arcadia) -> Result<Arc<AnimeCrossMap>> {
    {
        let guard = arc.anime_hub.cross_cache.lock();
        if let Some((map, at)) = guard.as_ref()
            && at.elapsed() < INDEX_CACHE_TTL
        {
            return Ok(Arc::clone(map));
        }
    }

    let custom_url = arc
        .api
        .anime_lists_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if custom_url.is_none() && any_mock_endpoint_configured(arc) {
        return Ok(Arc::new(AnimeCrossMap::default()));
    }
    let disk_path = if custom_url.is_none() {
        cache_file_path(arc, "anime-list-mini.json")
    } else {
        None
    };

    let json_bytes = if let Some(ref p) = disk_path
        && let Some(cached) = read_fresh_disk_cache(p)
    {
        cached
    } else {
        let url = custom_url.unwrap_or(DEFAULT_FRIBB_ANIME_LISTS_URL);
        let resp = arc.http_client.get(url).send().await.map_err(|e| {
            Error::IntegrationFailed(format!("anime-lists download failed: {}", e.without_url()))
        })?;
        if !resp.status().is_success() {
            return Err(Error::IntegrationFailed(format!(
                "anime-lists returned HTTP {}",
                resp.status().as_u16()
            )));
        }
        let raw = resp
            .bytes()
            .await
            .map_err(|e| Error::IntegrationFailed(format!("anime-lists body error: {e}")))?;
        let decoded = decompress_if_gzip_bounded(&raw)?;
        if let Some(ref p) = disk_path {
            let _ = std::fs::write(p, &decoded);
        }
        decoded
    };

    let parsed = tokio::task::spawn_blocking(move || parse_fribb_cross_map(&json_bytes))
        .await
        .map_err(|e| Error::IntegrationFailed(format!("anime-lists parse join error: {e}")))??;

    let shared = Arc::new(parsed);
    *arc.anime_hub.cross_cache.lock() = Some((Arc::clone(&shared), Instant::now()));
    Ok(shared)
}

fn parse_anidb_anime_detail_xml(xml_bytes: &[u8]) -> Result<AniDbLiveDetail> {
    let mut reader = Reader::from_reader(xml_bytes);
    reader.config_mut().trim_text(true);

    let mut media_type = None;
    let mut episodes = None;
    let mut start_date = None;
    let mut description = None;
    let mut picture_url = None;
    let mut rating = None;
    let mut studios = Vec::new();
    let mut titles = Vec::new();
    let mut episode_titles = BTreeMap::new();

    let mut stack: Vec<String> = Vec::new();
    let mut creator_type = String::new();
    let mut in_episode = false;
    let mut ep_is_regular = false;
    let mut ep_num = String::new();
    let mut ep_title_lang = String::new();
    let mut ep_pt: Option<String> = None;
    let mut ep_en: Option<String> = None;
    let mut ep_romaji: Option<String> = None;
    let mut text_buf = String::new();
    let mut buf = Vec::new();

    loop {
        let ev = reader
            .read_event_into(&mut buf)
            .map_err(|e| Error::IntegrationFailed(format!("AniDB XML parse error: {e}")))?;
        match ev {
            Event::Eof => break,
            Event::Start(e) => {
                let tag = e.name().as_ref().to_owned();
                if tag == "error" {
                    return Err(Error::IntegrationFailed(
                        "AniDB HTTP API returned an error or rate-limit ban".to_owned(),
                    ));
                }
                if tag == "episode" {
                    in_episode = true;
                    ep_is_regular = false;
                    ep_num.clear();
                    ep_pt = None;
                    ep_en = None;
                    ep_romaji = None;
                } else if in_episode && tag == "epno" {
                    ep_is_regular = e
                        .attributes()
                        .flatten()
                        .any(|a| a.key.as_ref() == "type" && a.value.as_ref() == "1");
                } else if in_episode && tag == "title" {
                    ep_title_lang.clear();
                    for a in e.attributes().flatten() {
                        if a.key.as_ref().ends_with("lang") {
                            ep_title_lang = a.value.as_ref().to_ascii_lowercase();
                        }
                    }
                } else if tag == "name" && stack.iter().any(|s| s == "creators") {
                    creator_type.clear();
                    for a in e.attributes().flatten() {
                        if a.key.as_ref() == "type" {
                            creator_type = a.value.as_ref().to_owned();
                        }
                    }
                }
                stack.push(tag);
                text_buf.clear();
            }
            Event::Text(t) => {
                text_buf.push_str(t.as_ref());
            }
            Event::End(e) => {
                let tag = e.name().as_ref().to_owned();
                let val = text_buf.trim().to_owned();
                let parent = stack.get(stack.len().saturating_sub(2)).map(String::as_str);

                if in_episode {
                    if tag == "epno" && ep_is_regular {
                        ep_num = val;
                    } else if tag == "title" && !val.is_empty() {
                        if ep_title_lang == "pt-br" || ep_title_lang == "pt" {
                            ep_pt = Some(val);
                        } else if ep_title_lang == "en" {
                            ep_en = Some(val);
                        } else if ep_title_lang == "x-jat" {
                            ep_romaji = Some(val);
                        }
                    } else if tag == "episode" {
                        if ep_is_regular
                            && !ep_num.is_empty()
                            && let Some(chosen) = ep_pt
                                .take()
                                .or_else(|| ep_en.take())
                                .or_else(|| ep_romaji.take())
                        {
                            episode_titles.insert(ep_num.clone(), chosen);
                        }
                        in_episode = false;
                    }
                } else {
                    match (parent, tag.as_str()) {
                        (Some("anime"), "type") if !val.is_empty() => media_type = Some(val),
                        (Some("anime"), "episodecount") => episodes = val.parse::<i32>().ok(),
                        (Some("anime"), "startdate") if !val.is_empty() => start_date = Some(val),
                        (Some("anime"), "description") if !val.is_empty() => {
                            description = Some(val);
                        }
                        (Some("anime"), "picture") if !val.is_empty() => {
                            picture_url =
                                Some(format!("https://cdn-eu.anidb.net/images/main/{val}"));
                        }
                        (Some("titles"), "title")
                            if is_valid_title_alias(&val) && !titles.contains(&val) =>
                        {
                            titles.push(val);
                        }
                        (Some("ratings"), "permanent") | (Some("ratings"), "temporary")
                            if rating.is_none() =>
                        {
                            rating = val.parse::<f64>().ok();
                        }
                        (Some("creators"), "name")
                            if creator_type.eq_ignore_ascii_case("Animation Work")
                                && !val.is_empty()
                                && !studios.contains(&val) =>
                        {
                            studios.push(val);
                        }
                        _ => {}
                    }
                }
                let _ = stack.pop();
                text_buf.clear();
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(AniDbLiveDetail {
        media_type,
        episodes,
        start_date,
        description,
        picture_url,
        rating,
        studios,
        titles,
        episode_titles,
    })
}

async fn fetch_optional_anidb_live_detail(arc: &Arcadia, aid: i64) -> Option<Arc<AniDbLiveDetail>> {
    let client_name = arc
        .api
        .anidb_client
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    let client_ver = arc.api.anidb_client_version.unwrap_or(1);

    if let Some(until) = *arc.anime_hub.anidb_banned_until.lock()
        && Instant::now() < until
    {
        return None;
    }
    if let Some((cached, at)) = arc.anime_hub.anidb_detail_cache.lock().get(&aid)
        && at.elapsed() < INDEX_CACHE_TTL
    {
        return Some(Arc::clone(cached));
    }

    let mut throttle = arc.anime_hub.anidb_throttle.lock().await;
    if let Some(last) = *throttle {
        let elapsed = last.elapsed();
        if elapsed < ANIDB_MIN_INTERVAL {
            tokio::time::sleep(ANIDB_MIN_INTERVAL.saturating_sub(elapsed)).await;
        }
    }
    *throttle = Some(Instant::now());

    let custom_base = arc
        .api
        .anidb_http_base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if custom_base.is_none() && any_mock_endpoint_configured(arc) {
        return None;
    }
    let base = custom_base.unwrap_or(DEFAULT_ANIDB_HTTP_API_URL);
    let url = format!(
        "{base}?request=anime&client={client_name}&clientver={client_ver}&protover=1&aid={aid}"
    );
    let resp = arc.http_client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let raw = resp.bytes().await.ok()?;
    let xml_bytes = decompress_if_gzip_bounded(&raw).ok()?;
    match parse_anidb_anime_detail_xml(&xml_bytes) {
        Ok(detail) => {
            let shared = Arc::new(detail);
            arc.anime_hub
                .anidb_detail_cache
                .lock()
                .insert(aid, (Arc::clone(&shared), Instant::now()));
            Some(shared)
        }
        Err(_) => {
            *arc.anime_hub.anidb_banned_until.lock() = Some(Instant::now() + ANIDB_BAN_COOLDOWN);
            None
        }
    }
}

#[derive(Deserialize)]
struct AniListEnvelope {
    data: Option<AniListMediaWrap>,
}

#[derive(Deserialize)]
struct AniListMediaWrap {
    #[serde(rename = "Media")]
    media: Option<AniListUnifiedMedia>,
}

#[derive(Clone, Deserialize)]
struct AniListUnifiedMedia {
    id: i64,
    #[serde(rename = "idMal")]
    id_mal: Option<i64>,
    format: Option<String>,
    #[serde(rename = "status")]
    _status: Option<String>,
    episodes: Option<i32>,
    #[serde(rename = "nextAiringEpisode")]
    next_airing_episode: Option<AniListNextAiringEpisode>,
    #[serde(rename = "averageScore")]
    average_score: Option<i32>,
    #[serde(rename = "meanScore")]
    mean_score: Option<i32>,
    title: AniListUnifiedTitle,
    #[serde(default)]
    synonyms: Vec<String>,
    description: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(rename = "coverImage")]
    cover_image: Option<AniListUnifiedCover>,
    #[serde(rename = "bannerImage")]
    banner_image: Option<String>,
    #[serde(rename = "startDate")]
    start_date: Option<AniListUnifiedDate>,
    studios: Option<AniListUnifiedStudios>,
    #[serde(default, rename = "streamingEpisodes")]
    streaming_episodes: Vec<AniListStreamingEp>,
}

#[derive(Clone, Deserialize)]
struct AniListNextAiringEpisode {
    episode: Option<i32>,
}

#[derive(Clone, Deserialize)]
struct AniListUnifiedTitle {
    romaji: Option<String>,
    english: Option<String>,
    native: Option<String>,
}

#[derive(Clone, Deserialize)]
struct AniListUnifiedCover {
    #[serde(rename = "extraLarge")]
    extra_large: Option<String>,
    large: Option<String>,
}

#[derive(Clone, Deserialize)]
struct AniListUnifiedDate {
    year: Option<i32>,
    month: Option<u32>,
    day: Option<u32>,
}

#[derive(Clone, Deserialize)]
struct AniListUnifiedStudios {
    #[serde(default)]
    nodes: Vec<AniListStudioItem>,
}

#[derive(Clone, Deserialize)]
struct AniListStudioItem {
    name: String,
}

#[derive(Clone, Deserialize)]
struct AniListStreamingEp {
    title: Option<String>,
}

fn parse_streaming_episode_title(raw: &str) -> Option<(String, String)> {
    // Format from AniList: "Episode 1 - The Journey's End" or "Episode 12 - Title"
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("Episode ")
        .or_else(|| trimmed.strip_prefix("Episódio "))?;
    let (num_part, title_part) = rest.split_once(" - ")?;
    let ep_num = num_part.trim().parse::<u16>().ok()?;
    let clean = title_part.trim();
    (!clean.is_empty()).then(|| (ep_num.to_string(), clean.to_owned()))
}

async fn fetch_anilist_unified(
    arc: &Arcadia,
    anilist_id: Option<i64>,
    mal_id: Option<i64>,
    search: Option<&str>,
) -> Option<AniListUnifiedMedia> {
    let (cache_key, body) = if let Some(id) = anilist_id {
        (
            format!("id:{id}"),
            serde_json::json!({ "query": ANILIST_QUERY_BY_ID, "variables": { "id": id } }),
        )
    } else if let Some(mid) = mal_id {
        (
            format!("mal:{mid}"),
            serde_json::json!({ "query": ANILIST_QUERY_BY_MAL, "variables": { "malId": mid } }),
        )
    } else {
        let q = search.map(str::trim).filter(|s| !s.is_empty())?;
        (
            format!("q:{}", q.to_ascii_lowercase()),
            serde_json::json!({ "query": ANILIST_QUERY_BY_SEARCH, "variables": { "search": q } }),
        )
    };

    if let Some((cached, at)) = arc.anime_hub.anilist_cache.lock().get(&cache_key)
        && at.elapsed() < INDEX_CACHE_TTL
    {
        return Some(cached.clone());
    }

    let custom_endpoint = arc
        .api
        .anilist_graphql_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if custom_endpoint.is_none() && any_mock_endpoint_configured(arc) {
        return None;
    }
    let endpoint = custom_endpoint.unwrap_or(ANILIST_GRAPHQL_URL);
    let resp = arc
        .http_client
        .post(endpoint)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let env: AniListEnvelope = resp.json().await.ok()?;
    let media = env.data.and_then(|d| d.media)?;
    {
        let mut guard = arc.anime_hub.anilist_cache.lock();
        let now = Instant::now();
        guard.insert(cache_key, (media.clone(), now));
        guard.insert(format!("id:{}", media.id), (media.clone(), now));
        if let Some(mid) = media.id_mal.filter(|&v| v > 0) {
            guard.insert(format!("mal:{mid}"), (media.clone(), now));
        }
    }
    Some(media)
}

fn enrich_cross_ids_from_map(cross_map: &AnimeCrossMap, ids: &mut AnimeCrossIds) -> Option<String> {
    let rec_idx = ids
        .anidb_id
        .as_deref()
        .and_then(|s| s.parse::<i64>().ok())
        .and_then(|id| cross_map.by_anidb.get(&id).copied())
        .or_else(|| {
            ids.anilist_id
                .as_deref()
                .and_then(|s| s.parse::<i64>().ok())
                .and_then(|id| cross_map.by_anilist.get(&id).copied())
        })
        .or_else(|| {
            ids.mal_id
                .as_deref()
                .and_then(|s| s.parse::<i64>().ok())
                .and_then(|id| cross_map.by_mal.get(&id).copied())
        })?;

    let rec = cross_map.records.get(rec_idx)?;
    if ids.anidb_id.is_none() {
        ids.anidb_id = rec.anidb_id.map(|v| v.to_string());
    }
    if ids.anilist_id.is_none() {
        ids.anilist_id = rec.anilist_id.map(|v| v.to_string());
    }
    if ids.mal_id.is_none() {
        ids.mal_id = rec.mal_id.map(|v| v.to_string());
    }
    if ids.kitsu_id.is_none() {
        ids.kitsu_id = rec.kitsu_id.map(|v| v.to_string());
    }
    if ids.tvdb_id.is_none() {
        ids.tvdb_id = rec.tvdb_id.map(|v| v.to_string());
    }
    if ids.tmdb_id.is_none() {
        ids.tmdb_id.clone_from(&rec.tmdb_id);
    }
    if ids.imdb_id.is_none() {
        ids.imdb_id.clone_from(&rec.imdb_id);
    }
    if ids.tvdb_season.is_none() {
        ids.tvdb_season = rec.tvdb_season;
    }
    rec.media_type.clone()
}

fn push_unique_alias(aliases: &mut Vec<String>, primary: &str, candidate: &str) {
    let clean = fold_styled_unicode(candidate.trim());
    if !is_valid_title_alias(&clean) {
        return;
    }
    if clean == primary {
        return;
    }
    if !aliases
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&clean))
        && aliases.len() < 20
    {
        aliases.push(clean);
    }
}

/// Resolves an AniDB, AniList, or MyAnimeList URL/ID or broken `.nzb` release name into unified metadata,
/// optionally creating or updating the local `TitleGroup`, studio `Artist`s, and `nzb_title_anime_metadata`.
fn seasonal_candidates(map: &AnimeCrossMap, base: &AnimeCrossIds, season: i16) -> Vec<i64> {
    let Some(series) = base
        .tvdb_id
        .as_deref()
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|v| *v > 0)
    else {
        return Vec::new();
    };
    let mut matches: Vec<_> = map
        .records
        .iter()
        .filter(|r| {
            r.tvdb_id == Some(series)
                && r.tvdb_season == Some(season)
                && r.media_type.as_deref().is_none_or(|kind| {
                    matches!(
                        kind.to_ascii_lowercase().as_str(),
                        "tv" | "tv series" | "ona" | "tv_short"
                    )
                })
        })
        .filter_map(|r| r.anidb_id)
        .collect();
    matches.sort_unstable();
    matches.dedup();
    matches
}

fn one_edit(a: &str, b: &str) -> bool {
    if !a.is_ascii() || !b.is_ascii() || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let i = short
        .bytes()
        .zip(long.bytes())
        .take_while(|(x, y)| x == y)
        .count();
    short.get(i + usize::from(short.len() == long.len())..) == long.get(i + 1..)
}

pub fn trustworthy(confidence: &str) -> bool {
    matches!(confidence, "exact" | "high")
}

pub async fn resolve_and_optionally_import_anime(
    arc: &Arcadia,
    raw_query: &str,
    import_to_catalog: bool,
    actor_user_id: Option<i32>,
) -> Result<ResolvedAnimeMetadata> {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return Err(Error::NzbInvalid("empty anime query".to_owned()));
    }

    let titles_idx = load_anidb_titles_index(arc).await.ok();
    let cross_map = load_cross_map(arc).await.ok();

    let mut ids = AnimeCrossIds::default();
    let mut confidence = "exact".to_owned();
    let mut matched_by = "provider_id".to_owned();
    let mut parsed_clean_title = trimmed.to_owned();
    let mut parsed_season = None;
    let mut parsed_year = None;
    let mut candidate_anidb_ids = Vec::new();
    let mut parsed_episode = None;
    let mut parsed_special: Option<SpecialKind> = None;

    match classify_anime_input(trimmed) {
        AnimeProviderInput::AniDb(aid) => {
            ids.anidb_id = Some(aid.to_string());
            matched_by = "anidb_id".to_owned();
        }
        AnimeProviderInput::AniList(al_id) => {
            ids.anilist_id = Some(al_id.to_string());
            matched_by = "anilist_id".to_owned();
        }
        AnimeProviderInput::Mal(mal_id) => {
            ids.mal_id = Some(mal_id.to_string());
            matched_by = "mal_id".to_owned();
        }
        AnimeProviderInput::NameOrRelease(raw_name) => {
            let parsed = parse_release_name(&raw_name);
            parsed_clean_title = if parsed.clean_title.is_empty() {
                fold_styled_unicode(&raw_name)
            } else {
                parsed.clean_title
            };
            parsed_season = parsed.season.and_then(|v| i16::try_from(v).ok());
            parsed_episode = parsed
                .episode
                .or(parsed.absolute_episode)
                .and_then(|v| i16::try_from(v).ok());
            parsed_year = parsed.year.map(i32::from);
            parsed_special = parsed.special_kind;

            let lookup_key = normalize_anime_lookup_key(&parsed_clean_title);
            if let Some(ref idx) = titles_idx
                && let Some(candidates) = idx.by_norm_key.get(&lookup_key)
                && !candidates.is_empty()
            {
                let mut sorted = candidates.clone();
                sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                if let Some(&(best_aid, best_weight)) = sorted.first() {
                    let tied_top = sorted.iter().filter(|(_, w)| *w == best_weight).count();
                    candidate_anidb_ids = sorted.iter().take(8).map(|v| v.0).collect();
                    candidate_anidb_ids.dedup();
                    ids.anidb_id = Some(best_aid.to_string());
                    matched_by = "anidb_title_dump".to_owned();
                    confidence = if best_weight >= 4 && tied_top == 1 {
                        "exact".to_owned()
                    } else if best_weight >= 3 && tied_top == 1 {
                        "high".to_owned()
                    } else {
                        "ambiguous".to_owned()
                    };
                }
            } else {
                matched_by = "title_search".to_owned();
                confidence = "high".to_owned();
            }
        }
    }

    if matched_by == "title_search"
        && (5..=64).contains(&parsed_clean_title.len())
        && let Some(idx) = titles_idx.as_ref()
    {
        let key = normalize_anime_lookup_key(&parsed_clean_title);
        let mut near: Vec<_> = idx
            .by_norm_key
            .iter()
            .filter(|(k, _)| one_edit(&key, k))
            .flat_map(|(_, v)| v.iter().filter(|(_, w)| *w > 0).map(|(id, _)| *id))
            .collect();
        near.sort_unstable();
        near.dedup();
        near.truncate(8);
        if let Some(aid) = near.first() {
            ids.anidb_id = Some(aid.to_string());
            matched_by = "suggestion".to_owned();
            confidence = "ambiguous".to_owned();
            candidate_anidb_ids = near;
        }
    }
    let mut cross_media_type = None;
    if let Some(ref map) = cross_map {
        cross_media_type = enrich_cross_ids_from_map(map, &mut ids);
        if let Some(season) = parsed_season.filter(|s| *s > 0)
            && ids.tvdb_season != Some(season)
            && (season > 1 || ids.tvdb_season.is_some())
        {
            let matches = seasonal_candidates(map, &ids, season);
            if let [aid] = matches.as_slice()
                && matched_by != "suggestion"
            {
                ids = AnimeCrossIds {
                    anidb_id: Some(aid.to_string()),
                    ..Default::default()
                };
                cross_media_type = enrich_cross_ids_from_map(map, &mut ids);
                matched_by = "tvdb_season".to_owned();
                if confidence != "ambiguous" {
                    confidence = "high".to_owned();
                }
            } else if !matches.is_empty() {
                confidence = "ambiguous".to_owned();
            }
            candidate_anidb_ids = matches;
        }
    }

    let anilist_num = ids
        .anilist_id
        .as_deref()
        .and_then(|s| s.parse::<i64>().ok());
    let mal_num = ids.mal_id.as_deref().and_then(|s| s.parse::<i64>().ok());
    let search_fallback = if anilist_num.is_none() && mal_num.is_none() && ids.anidb_id.is_none() {
        Some(parsed_clean_title.as_str())
    } else {
        None
    };

    let anilist_media = fetch_anilist_unified(arc, anilist_num, mal_num, search_fallback).await;

    if let Some(ref al) = anilist_media {
        if ids.anilist_id.is_none() {
            ids.anilist_id = Some(al.id.to_string());
        }
        if ids.mal_id.is_none()
            && let Some(m) = al.id_mal
            && m > 0
        {
            ids.mal_id = Some(m.to_string());
        }
        if let Some(ref map) = cross_map {
            let extra_type = enrich_cross_ids_from_map(map, &mut ids);
            if cross_media_type.is_none() {
                cross_media_type = extra_type;
            }
        }
    }

    let anidb_num = ids.anidb_id.as_deref().and_then(|s| s.parse::<i64>().ok());
    let anidb_dump_rec = match (titles_idx.as_ref(), anidb_num) {
        (Some(idx), Some(aid)) => idx.by_aid.get(&aid).cloned(),
        _ => None,
    };
    let anidb_live = match anidb_num {
        Some(aid) => fetch_optional_anidb_live_detail(arc, aid).await,
        None => None,
    };

    let mal_meta = match ids.mal_id.as_deref().and_then(|s| s.parse::<i64>().ok()) {
        Some(mid)
            if !any_mock_endpoint_configured(arc)
                || arc.api.jikan_base_url.is_some()
                || arc.api.mal_client_id.is_some() =>
        {
            fetch_mal_anime_by_id(arc, mid).await.ok()
        }
        _ => None,
    };

    if anidb_dump_rec.is_none()
        && anidb_live.is_none()
        && anilist_media.is_none()
        && mal_meta.is_none()
    {
        return Err(Error::ExternalResourceNotFound(
            "AniDB / AniList / MyAnimeList",
        ));
    }

    if parsed_season
        .zip(ids.tvdb_season)
        .is_some_and(|(a, b)| a != b)
        && candidate_anidb_ids.len() <= 1
    {
        confidence = "conflict".to_owned();
    } else if parsed_season.is_some_and(|s| s > 1) && ids.tvdb_season.is_none() {
        confidence = "ambiguous".to_owned();
    }
    if let Some(al) = &anilist_media
        && (ids
            .anilist_id
            .as_ref()
            .is_some_and(|v| v != &al.id.to_string())
            || al
                .id_mal
                .filter(|v| *v > 0)
                .zip(ids.mal_id.as_ref())
                .is_some_and(|(n, v)| v != &n.to_string()))
    {
        confidence = "conflict".to_owned();
    }
    if parsed_season.is_none() {
        parsed_season = ids.tvdb_season;
    }

    let display_title_pt = anidb_dump_rec
        .as_ref()
        .and_then(|r| r.pt_br_title.clone())
        .filter(|s| is_valid_title_alias(s));

    let title_english = anilist_media
        .as_ref()
        .and_then(|a| a.title.english.clone())
        .or_else(|| mal_meta.as_ref().and_then(|m| m.title_english.clone()))
        .or_else(|| anidb_dump_rec.as_ref().and_then(|r| r.en_title.clone()))
        .map(|s| fold_styled_unicode(s.trim()))
        .filter(|s| is_valid_title_alias(s));

    let title_romaji = anilist_media
        .as_ref()
        .and_then(|a| a.title.romaji.clone())
        .or_else(|| mal_meta.as_ref().map(|m| m.title.clone()))
        .or_else(|| anidb_dump_rec.as_ref().and_then(|r| r.main_title.clone()))
        .or_else(|| anidb_live.as_ref().and_then(|d| d.titles.first().cloned()))
        .map(|s| fold_styled_unicode(s.trim()))
        .filter(|s| !s.is_empty());

    let title_japanese = anilist_media
        .as_ref()
        .and_then(|a| a.title.native.clone())
        .or_else(|| mal_meta.as_ref().and_then(|m| m.title_japanese.clone()))
        .or_else(|| anidb_dump_rec.as_ref().and_then(|r| r.ja_title.clone()))
        .filter(|s| is_valid_title_alias(s));

    let canonical_title = title_romaji
        .clone()
        .or_else(|| title_english.clone())
        .or_else(|| display_title_pt.clone())
        .unwrap_or_else(|| parsed_clean_title.clone());

    let mut aliases = Vec::new();
    for opt in [
        display_title_pt.as_deref(),
        title_english.as_deref(),
        title_romaji.as_deref(),
        title_japanese.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        push_unique_alias(&mut aliases, &canonical_title, opt);
    }
    if let Some(ref rec) = anidb_dump_rec {
        for syn in rec.synonyms.iter().chain(rec.short_titles.iter()) {
            push_unique_alias(&mut aliases, &canonical_title, syn);
        }
    }
    if let Some(ref live) = anidb_live {
        for t in &live.titles {
            push_unique_alias(&mut aliases, &canonical_title, t);
        }
    }
    if let Some(ref al) = anilist_media {
        for syn in &al.synonyms {
            push_unique_alias(&mut aliases, &canonical_title, syn);
        }
    }
    if let Some(ref mal) = mal_meta {
        for syn in &mal.synonyms {
            push_unique_alias(&mut aliases, &canonical_title, syn);
        }
    }

    let raw_fmt = mal_meta
        .as_ref()
        .map(|m| m.media_type.as_str())
        .or_else(|| anilist_media.as_ref().and_then(|a| a.format.as_deref()))
        .or_else(|| anidb_live.as_ref().and_then(|d| d.media_type.as_deref()))
        .or(cross_media_type.as_deref())
        .or(match parsed_special {
            Some(SpecialKind::Special) => Some("Special"),
            Some(SpecialKind::Ova) => Some("OVA"),
            Some(SpecialKind::Ona) => Some("ONA"),
            Some(SpecialKind::Movie) => Some("Movie"),
            _ => None,
        });
    let format_kind = format_kind_label_pt(raw_fmt);

    let episodes = mal_meta
        .as_ref()
        .and_then(|m| m.episodes)
        .or_else(|| anilist_media.as_ref().and_then(|a| a.episodes))
        .or_else(|| anidb_live.as_ref().and_then(|d| d.episodes));
    let aired_episodes = if episodes.is_none() {
        anilist_media
            .as_ref()
            .and_then(|a| a.next_airing_episode.as_ref())
            .and_then(|n| n.episode)
            .filter(|&ep| ep > 1)
            .map(|ep| ep - 1)
    } else {
        None
    };

    let (year, release_date_obj, only_year_known) = if let Some(ref mal) = mal_meta
        && (mal.release_date.is_some() || mal.year.is_some())
    {
        (mal.year, mal.release_date, mal.only_year_known)
    } else if let Some(d) = anilist_media.as_ref().and_then(|a| a.start_date.as_ref()) {
        match (d.year, d.month, d.day) {
            (Some(y), Some(m), Some(day)) => (Some(y), NaiveDate::from_ymd_opt(y, m, day), false),
            (Some(y), _, _) => (Some(y), NaiveDate::from_ymd_opt(y, 1, 1), true),
            _ => (None, None, false),
        }
    } else if let Some(raw_date) = anidb_live.as_ref().and_then(|d| d.start_date.as_deref()) {
        if let Ok(full) = NaiveDate::parse_from_str(raw_date, "%Y-%m-%d") {
            (Some(chrono::Datelike::year(&full)), Some(full), false)
        } else {
            let yr = raw_date.get(..4).and_then(|y| y.parse::<i32>().ok());
            (
                yr,
                yr.and_then(|y| NaiveDate::from_ymd_opt(y, 1, 1)),
                yr.is_some(),
            )
        }
    } else {
        (None, None, false)
    };

    let expected_format = match parsed_special {
        Some(SpecialKind::Movie) => Some("Filme"),
        Some(SpecialKind::Ova) => Some("OVA"),
        Some(SpecialKind::Ona) => Some("ONA"),
        Some(SpecialKind::Special) => Some("Especial"),
        _ => None,
    };
    if expected_format.is_some_and(|f| f != format_kind)
        || parsed_year.zip(year).is_some_and(|(y, actual)| y != actual)
    {
        confidence = "conflict".to_owned();
    }
    let mal_score = mal_meta.as_ref().and_then(|m| m.score).or_else(|| {
        anilist_media
            .as_ref()
            .and_then(|a| a.average_score.or(a.mean_score))
            .map(|s| f64::from(s) / 10.0)
    });
    let anidb_score = anidb_live.as_ref().and_then(|d| d.rating);

    let cover_url = anilist_media
        .as_ref()
        .and_then(|a| a.cover_image.as_ref())
        .and_then(|c| c.extra_large.clone().or_else(|| c.large.clone()))
        .or_else(|| mal_meta.as_ref().and_then(|m| m.cover_url.clone()))
        .or_else(|| anidb_live.as_ref().and_then(|d| d.picture_url.clone()));

    let banner_url = anilist_media
        .as_ref()
        .and_then(|a| a.banner_image.clone())
        .or_else(|| mal_meta.as_ref().and_then(|m| m.banner_url.clone()));

    let mut studios: Vec<String> = Vec::new();
    for s in anilist_media
        .as_ref()
        .and_then(|a| a.studios.as_ref())
        .map(|st| st.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .chain(
            mal_meta
                .as_ref()
                .map(|m| m.studios.iter().map(String::as_str).collect::<Vec<_>>())
                .unwrap_or_default(),
        )
        .chain(
            anidb_live
                .as_ref()
                .map(|d| d.studios.iter().map(String::as_str).collect::<Vec<_>>())
                .unwrap_or_default(),
        )
    {
        let clean = s.trim();
        if !clean.is_empty() && !studios.iter().any(|e| e.eq_ignore_ascii_case(clean)) {
            studios.push(clean.to_owned());
        }
    }

    let mut raw_genres = Vec::new();
    if let Some(ref al) = anilist_media {
        raw_genres.extend(al.genres.iter().cloned());
    }
    if let Some(ref mal) = mal_meta {
        raw_genres.extend(mal.genres.iter().cloned());
    }
    let tags = normalize_anime_tags_pt(&raw_genres, &format_kind);

    let synopsis = anilist_media
        .as_ref()
        .and_then(|a| a.description.clone())
        .or_else(|| mal_meta.as_ref().map(|m| m.synopsis.clone()))
        .or_else(|| anidb_live.as_ref().and_then(|d| d.description.clone()))
        .unwrap_or_default()
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<i>", "")
        .replace("</i>", "")
        .trim()
        .to_owned();

    let mut episode_titles = BTreeMap::new();
    if let Some(ref al) = anilist_media {
        for se in &al.streaming_episodes {
            if let Some(ref raw_t) = se.title
                && let Some((ep_k, ep_v)) = parse_streaming_episode_title(raw_t)
            {
                episode_titles.insert(ep_k, ep_v);
            }
        }
    }
    if let Some(ref live) = anidb_live {
        for (k, v) in &live.episode_titles {
            episode_titles.insert(k.clone(), v.clone());
        }
    }

    let is_movie = format_kind.eq_ignore_ascii_case("Filme");
    let external_links = build_canonical_external_links(&ids, is_movie);

    let mut lookup_names: Vec<String> = std::iter::once(canonical_title.to_ascii_lowercase())
        .chain(aliases.iter().map(|a| a.to_ascii_lowercase()))
        .collect();
    lookup_names.sort();
    lookup_names.dedup();

    // Match existing catalog entries only on per-entry anime IDs (never shared franchise TMDB/IMDb links).
    let identity_links: Vec<String> = external_links
        .iter()
        .filter(|u| {
            let low = u.to_ascii_lowercase();
            low.contains("anidb.net/anime/")
                || low.contains("anilist.co/anime/")
                || low.contains("myanimelist.net/anime/")
        })
        .cloned()
        .collect();
    let mut title_group_id = arc
        .pool
        .find_existing_anime_title_group(&identity_links, &lookup_names)
        .await?;
    let mut created_title_group = false;

    if import_to_catalog
        && let Some(uid) = actor_user_id
        && trustworthy(&confidence)
    {
        if let Some(existing_id) = title_group_id {
            let tg = arc.pool.find_title_group(existing_id).await?;
            let mut merged_aliases = tg.name_aliases.clone();
            for a in &aliases {
                push_unique_alias(&mut merged_aliases, &tg.name, a);
            }
            let mut merged_links = external_links.clone();
            for old_l in &tg.external_links {
                if !old_l.trim().is_empty() && !merged_links.iter().any(|l| l == old_l) {
                    merged_links.push(old_l.clone());
                }
            }
            arc.pool
                .update_title_group_aliases_and_links(existing_id, &merged_aliases, &merged_links)
                .await?;
            affiliate_studios_if_missing(arc, existing_id, &studios, uid).await;
        } else {
            let form = build_user_title_group_from_resolved(
                arc,
                &canonical_title,
                &aliases,
                &synopsis,
                &format_kind,
                mal_score,
                anidb_score,
                &studios,
                &tags,
                &external_links,
                cover_url.as_deref(),
                banner_url.as_deref(),
                release_date_obj,
                only_year_known,
            )
            .await?;
            let created = arc.pool.create_title_group(&form, uid).await?;
            title_group_id = Some(created.id);
            created_title_group = true;
            affiliate_studios_if_missing(arc, created.id, &studios, uid).await;
            arc.home_page_cache.invalidate_title_group_sections();
        }
    }

    if import_to_catalog
        && trustworthy(&confidence)
        && let Some(tg_id) = title_group_id
    {
        let ep_json =
            serde_json::to_value(&episode_titles).unwrap_or_else(|_| serde_json::json!({}));
        arc.pool
            .upsert_title_anime_metadata(&UpsertNzbTitleAnimeMetadata {
                title_group_id: tg_id,
                anidb_id: ids.anidb_id.clone(),
                anilist_id: ids.anilist_id.clone(),
                mal_id: ids.mal_id.clone(),
                tvdb_id: ids.tvdb_id.clone(),
                tmdb_id: ids.tmdb_id.clone(),
                imdb_id: ids.imdb_id.clone(),
                format_kind: Some(format_kind.clone()),
                mal_score,
                anidb_score,
                studio_name: studios.first().cloned(),
                total_episodes: episodes,
                aired_episodes,
                primary_season: ids.tvdb_season,
                season_episode_counts: serde_json::json!({}),
                episode_titles: ep_json,
            })
            .await?;
    }

    Ok(ResolvedAnimeMetadata {
        candidate_anidb_ids,
        confidence,
        matched_by,
        parsed_clean_title,
        canonical_title,
        display_title_pt,
        title_english,
        title_japanese,
        aliases,
        synopsis,
        format_kind,
        episodes,
        aired_episodes,
        year,
        release_date: release_date_obj.map(|d| d.to_string()),
        only_year_known,
        mal_score,
        anidb_score,
        cover_url,
        banner_url,
        studios,
        tags,
        external_links,
        ids,
        episode_titles,
        parsed_season,
        parsed_episode,
        title_group_id,
        created_title_group,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "constructs UserCreatedTitleGroup from all unified anime metadata fields"
)]
pub async fn build_user_title_group_from_resolved(
    arc: &Arcadia,
    canonical_title: &str,
    aliases: &[String],
    synopsis: &str,
    format_kind: &str,
    mal_score: Option<f64>,
    anidb_score: Option<f64>,
    studios: &[String],
    tags: &[String],
    external_links: &[String],
    cover_url: Option<&str>,
    banner_url: Option<&str>,
    release_date: Option<NaiveDate>,
    only_year_known: bool,
) -> Result<UserCreatedTitleGroup> {
    let content_type = if format_kind.eq_ignore_ascii_case("Filme") {
        ContentType::Movie
    } else {
        ContentType::TVShow
    };

    let mut tagline_parts = Vec::new();
    if let Some(ms) = mal_score {
        tagline_parts.push(format!("★ {ms:.2} MAL"));
    }
    if let Some(as_) = anidb_score {
        tagline_parts.push(format!("★ {as_:.2} AniDB"));
    }
    if let Some(studio) = studios.first() {
        tagline_parts.push(studio.clone());
    }
    let tagline = (!tagline_parts.is_empty()).then(|| tagline_parts.join(" · "));

    let description = if synopsis.trim().is_empty() {
        format!("Título catalogado na curadoria Arcadia NZB ({canonical_title}).")
    } else {
        synopsis.to_owned()
    };

    let mut resolved_tags = arc.pool.resolve_tag_names(tags).await?;
    for raw_tag in tags {
        if !resolved_tags.contains(raw_tag) {
            resolved_tags.push(raw_tag.clone());
        }
    }
    resolved_tags.sort();
    resolved_tags.dedup();

    Ok(UserCreatedTitleGroup {
        name: canonical_title.to_owned(),
        name_aliases: aliases.to_vec(),
        description,
        original_language: None,
        country_from: Some("JP".to_owned()),
        covers: cover_url.map(str::to_owned).into_iter().collect(),
        external_links: external_links.to_vec(),
        trailers: Vec::new(),
        category: None,
        content_type,
        tags: resolved_tags,
        tagline,
        platform: None,
        original_release_date: release_date,
        original_release_date_only_year_known: only_year_known,
        affiliated_artists: Vec::new(),
        series_id: None,
        screenshots: banner_url.map(str::to_owned).into_iter().collect(),
        master_group_id: None,
    })
}

pub async fn affiliate_studios_if_missing(
    arc: &Arcadia,
    title_group_id: i32,
    studios: &[String],
    user_id: i32,
) {
    let Some(primary_studio) = studios.first().map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return;
    };
    let to_create = vec![UserCreatedArtist {
        name: primary_studio.to_owned(),
        aliases: Vec::new(),
        description: format!("Estúdio de animação ({primary_studio})."),
        pictures: Vec::new(),
        external_links: Vec::new(),
    }];
    let Ok(created_artists) = arc.pool.create_artists(&to_create, user_id).await else {
        return;
    };
    let Some(artist) = created_artists.first() else {
        return;
    };
    let affiliations = vec![UserCreatedAffiliatedArtist {
        title_group_id,
        artist_id: artist.id,
        roles: vec![ArtistRole::Producer],
        nickname: None,
    }];
    let _ = arc
        .pool
        .create_artists_affiliation(&affiliations, user_id)
        .await;
}

pub async fn fetch_tmdb_tv_season_counts(
    arc: &Arcadia,
    tmdb_tv_id: u64,
) -> Option<serde_json::Value> {
    let api_key = arc.api.tmdb_api_key.clone()?;
    let client =
        crate::handlers::external_db::get_tmdb_data::build_tmdb_client(&arc.http_client, api_key);
    let tv_show = client
        .get_tvshow_details(tmdb_tv_id, &Default::default())
        .await
        .ok()?;
    let mut map = serde_json::Map::new();
    for season in tv_show.seasons {
        if season.inner.season_number > 0 && season.episode_count > 0 {
            map.insert(
                season.inner.season_number.to_string(),
                serde_json::json!(season.episode_count),
            );
        }
    }
    (!map.is_empty()).then_some(serde_json::Value::Object(map))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_names_never_authorize_writes() {
        assert!(one_edit("friren", "frieren"));
        assert!(!one_edit("fren", "frieren"));
        for status in ["ambiguous", "conflict", "low", "unmatched"] {
            assert!(!trustworthy(status));
        }
    }

    #[test]
    fn parses_anidb_urls_and_shorthands() {
        assert_eq!(parse_anidb_id("18846"), Some(18846));
        assert_eq!(parse_anidb_id("a18846"), Some(18846));
        assert_eq!(parse_anidb_id("aid:18846"), Some(18846));
        assert_eq!(parse_anidb_id("https://anidb.net/anime/18846"), Some(18846));
        assert_eq!(
            parse_anidb_id("https://anidb.net/perl-bin/animedb.pl?show=anime&aid=18846"),
            Some(18846)
        );
        assert_eq!(parse_anidb_id("https://evil.example/anime/18846"), None);
    }

    #[test]
    fn parses_anidb_titles_xml_and_fribb_cross_map() {
        let sample_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<animetitles>
  <anime aid="17861">
    <title type="main" xml:lang="x-jat">Sousou no Frieren</title>
    <title type="official" xml:lang="en">Frieren: Beyond Journey's End</title>
    <title type="official" xml:lang="pt-BR">Frieren e a Jornada para o Além</title>
    <title type="syn" xml:lang="en">At once stylish and surreal, this overly long paragraph ends with a period and has far too many words to be a valid title alias.</title>
  </anime>
</animetitles>"#
            .as_bytes();
        let idx = parse_anidb_titles_xml_bytes(sample_xml).ok();
        assert!(idx.is_some());
        if let Some(idx) = idx {
            let rec = idx.by_aid.get(&17861);
            assert!(rec.is_some());
            if let Some(r) = rec {
                assert_eq!(
                    r.pt_br_title.as_deref(),
                    Some("Frieren e a Jornada para o Além")
                );
                assert!(r.synonyms.is_empty());
            }
            assert!(idx.by_norm_key.contains_key("sousou no frieren"));
        }

        let sample_json = br#"[
            {"type":"TV","anidb_id":17861,"anilist_id":154587,"mal_id":52991,"tvdb_id":424536,"themoviedb_id":{"tv":209867},"imdb_id":["tt22248376"],"season":{"tvdb":1}}
        ]"#;
        let map = parse_fribb_cross_map(sample_json).ok();
        assert!(map.is_some());
        if let Some(map) = map {
            let mut ids = AnimeCrossIds {
                anidb_id: Some("17861".to_owned()),
                ..AnimeCrossIds::default()
            };
            let _ = enrich_cross_ids_from_map(&map, &mut ids);
            assert_eq!(ids.anilist_id.as_deref(), Some("154587"));
            assert_eq!(ids.mal_id.as_deref(), Some("52991"));
            assert_eq!(ids.tvdb_id.as_deref(), Some("424536"));
            assert_eq!(ids.tmdb_id.as_deref(), Some("209867"));
            assert_eq!(ids.imdb_id.as_deref(), Some("tt22248376"));
        }
    }
}
