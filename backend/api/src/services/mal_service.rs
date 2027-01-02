use arcadia_common::{
    error::{Error, Result},
    nzb::{fold_styled_unicode, is_valid_title_alias},
};
use arcadia_storage::models::title_group::{ContentType, UserCreatedTitleGroup};
use chrono::{DateTime, NaiveDate, Utc};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{
    Arcadia,
    services::anime_hub_service::{format_kind_label_pt, normalize_anime_tags_pt},
};

const MAL_CACHE_TTL: Duration = Duration::from_secs(6 * 3600);
const MAL_API_V2_BASE: &str = "https://api.myanimelist.net/v2";
const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";

const ANILIST_BY_MAL_QUERY: &str = r#"
query ($malId: Int!) {
  Media(idMal: $malId, type: ANIME) {
    id
    idMal
    format
    episodes
    averageScore
    meanScore
    title { romaji english native }
    synonyms
    description(asHtml: false)
    genres
    coverImage { extraLarge large }
    bannerImage
    startDate { year month day }
    studios(isMain: true) { nodes { name } }
  }
}
"#;

const ANILIST_RANKING_QUERY: &str = r#"
query ($perPage: Int!, $format: MediaFormat, $sort: [MediaSort]) {
  Page(perPage: $perPage) {
    media(type: ANIME, format: $format, sort: $sort) {
      id
      idMal
      format
      episodes
      averageScore
      meanScore
      title { romaji english native }
      synonyms
      description(asHtml: false)
      genres
      coverImage { extraLarge large }
      bannerImage
      startDate { year month day }
      studios(isMain: true) { nodes { name } }
    }
  }
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MalRankingKind {
    Special,
    All,
    Tv,
    Movie,
    Ova,
    ByPopularity,
}

impl MalRankingKind {
    pub fn from_query_param(raw: Option<&str>) -> Result<Self> {
        match raw
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("special")
            .to_ascii_lowercase()
            .as_str()
        {
            "special" | "specials" => Ok(Self::Special),
            "all" => Ok(Self::All),
            "tv" => Ok(Self::Tv),
            "movie" | "movies" => Ok(Self::Movie),
            "ova" => Ok(Self::Ova),
            "bypopularity" | "popular" => Ok(Self::ByPopularity),
            other => Err(Error::NzbInvalid(format!(
                "unsupported MyAnimeList ranking kind: {other}"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Special => "special",
            Self::All => "all",
            Self::Tv => "tv",
            Self::Movie => "movie",
            Self::Ova => "ova",
            Self::ByPopularity => "bypopularity",
        }
    }

    pub const fn mal_source_url(self) -> &'static str {
        match self {
            Self::Special => "https://myanimelist.net/topanime.php?type=special",
            Self::All => "https://myanimelist.net/topanime.php",
            Self::Tv => "https://myanimelist.net/topanime.php?type=tv",
            Self::Movie => "https://myanimelist.net/topanime.php?type=movie",
            Self::Ova => "https://myanimelist.net/topanime.php?type=ova",
            Self::ByPopularity => "https://myanimelist.net/topanime.php?type=bypopularity",
        }
    }

    pub const fn collage_title(self) -> &'static str {
        match self {
            Self::Special => "Top Especiais — MyAnimeList",
            Self::All => "Top Geral de Animes — MyAnimeList",
            Self::Tv => "Top Séries de Anime — MyAnimeList",
            Self::Movie => "Top Filmes de Anime — MyAnimeList",
            Self::Ova => "Top OVAs — MyAnimeList",
            Self::ByPopularity => "Animes Mais Populares — MyAnimeList",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MalAnimeMetadata {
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
    pub release_date: Option<NaiveDate>,
    pub only_year_known: bool,
    pub synopsis: String,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub studios: Vec<String>,
    pub genres: Vec<String>,
    pub mal_url: String,
}

#[derive(Debug, Clone)]
pub struct FetchedMalRanking {
    pub provider: String,
    pub cached_at: DateTime<Utc>,
    pub items: Vec<MalAnimeMetadata>,
}

type CacheKey = (MalRankingKind, usize);

#[derive(Default)]
pub struct MalRankingCache {
    entries: Mutex<HashMap<CacheKey, (Arc<FetchedMalRanking>, Instant)>>,
    singles: Mutex<HashMap<i64, (MalAnimeMetadata, Instant)>>,
}

impl MalRankingCache {
    pub fn get(&self, kind: MalRankingKind, limit: usize) -> Option<Arc<FetchedMalRanking>> {
        let guard = self.entries.lock();
        let (entry, stored_at) = guard.get(&(kind, limit))?;
        (stored_at.elapsed() < MAL_CACHE_TTL).then(|| Arc::clone(entry))
    }

    pub fn insert(&self, kind: MalRankingKind, limit: usize, ranking: Arc<FetchedMalRanking>) {
        self.entries
            .lock()
            .insert((kind, limit), (ranking, Instant::now()));
    }

    pub fn get_single(&self, mal_id: i64) -> Option<MalAnimeMetadata> {
        let guard = self.singles.lock();
        let (entry, stored_at) = guard.get(&mal_id)?;
        (stored_at.elapsed() < MAL_CACHE_TTL).then(|| entry.clone())
    }

    pub fn insert_single(&self, mal_id: i64, item: MalAnimeMetadata) {
        self.singles.lock().insert(mal_id, (item, Instant::now()));
    }
}

/// Parses a MyAnimeList numeric ID (`60022`) or anime URL (`https://myanimelist.net/anime/60022/...`).
pub fn parse_mal_id(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if let Ok(id) = trimmed.parse::<i64>() {
        return (id > 0).then_some(id);
    }
    let parsed = reqwest::Url::parse(trimmed).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host != "myanimelist.net" && host != "www.myanimelist.net" {
        return None;
    }
    let mut segments = parsed.path_segments()?;
    let kind = segments.next()?;
    let id_str = segments.next()?;
    if !kind.eq_ignore_ascii_case("anime") {
        return None;
    }
    id_str.parse::<i64>().ok().filter(|&id| id > 0)
}

pub fn mal_metadata_to_user_title_group(item: &MalAnimeMetadata) -> UserCreatedTitleGroup {
    let primary_title = fold_styled_unicode(item.title.trim());
    let mut name_aliases = Vec::new();
    for candidate in [item.title_english.clone(), item.title_japanese.clone()]
        .into_iter()
        .flatten()
        .chain(item.synonyms.iter().cloned())
    {
        let clean = fold_styled_unicode(candidate.trim());
        if is_valid_title_alias(&clean)
            && clean != primary_title
            && !name_aliases
                .iter()
                .any(|e: &String| e.eq_ignore_ascii_case(&clean))
        {
            name_aliases.push(clean);
        }
    }

    let content_type = if item.media_type.eq_ignore_ascii_case("movie") {
        ContentType::Movie
    } else {
        ContentType::TVShow
    };

    let mut external_links = vec![item.mal_url.clone()];
    if let Some(anilist_id) = item.anilist_id {
        external_links.push(format!("https://anilist.co/anime/{anilist_id}"));
    }

    let fmt_pt = format_kind_label_pt(Some(&item.media_type));
    let mut tags = normalize_anime_tags_pt(&item.genres, &fmt_pt);
    tags.push("myanimelist".to_owned());
    tags.sort();
    tags.dedup();

    let tagline = match (item.score, item.studios.first()) {
        (Some(score), Some(studio)) => Some(format!("★ {score:.2} MyAnimeList · {studio}")),
        (Some(score), None) => Some(format!("★ {score:.2} MyAnimeList")),
        (None, Some(studio)) => Some(studio.clone()),
        (None, None) => None,
    };

    let description = if item.synopsis.trim().is_empty() {
        format!("Título catalogado via MyAnimeList ({}).", item.mal_url)
    } else {
        item.synopsis.clone()
    };

    UserCreatedTitleGroup {
        name: primary_title,
        name_aliases,
        description,
        original_language: None,
        country_from: Some("JP".to_owned()),
        covers: item.cover_url.clone().into_iter().collect(),
        external_links,
        trailers: Vec::new(),
        category: None,
        content_type,
        tags,
        tagline,
        platform: None,
        original_release_date: item.release_date,
        original_release_date_only_year_known: item.only_year_known,
        affiliated_artists: Vec::new(),
        series_id: None,
        screenshots: item.banner_url.clone().into_iter().collect(),
        master_group_id: None,
    }
}

pub async fn fetch_mal_top_ranking(
    arc: &Arcadia,
    kind: MalRankingKind,
    limit: usize,
    force_refresh: bool,
) -> Result<Arc<FetchedMalRanking>> {
    let clamped_limit = limit.clamp(1, 25);
    if !force_refresh && let Some(cached) = arc.mal_ranking_cache.get(kind, clamped_limit) {
        return Ok(cached);
    }

    if let Some(client_id) = arc
        .api
        .mal_client_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match fetch_mal_v2_ranking(&arc.http_client, client_id, kind, clamped_limit).await {
            Ok(items) => {
                let ranking = Arc::new(FetchedMalRanking {
                    provider: "mal_v2".to_owned(),
                    cached_at: Utc::now(),
                    items,
                });
                arc.mal_ranking_cache
                    .insert(kind, clamped_limit, Arc::clone(&ranking));
                return Ok(ranking);
            }
            Err(err) => log::warn!("MyAnimeList v2 ranking fetch failed, falling back: {err}"),
        }
    }

    if let Some(jikan_base) = arc
        .api
        .jikan_base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match fetch_jikan_ranking(&arc.http_client, jikan_base, kind, clamped_limit).await {
            Ok(items) => {
                let ranking = Arc::new(FetchedMalRanking {
                    provider: "jikan_v4".to_owned(),
                    cached_at: Utc::now(),
                    items,
                });
                arc.mal_ranking_cache
                    .insert(kind, clamped_limit, Arc::clone(&ranking));
                return Ok(ranking);
            }
            Err(err) => log::warn!("Jikan v4 ranking fetch failed, falling back: {err}"),
        }
    }

    let items = fetch_anilist_mal_ranking(&arc.http_client, kind, clamped_limit).await?;
    let ranking = Arc::new(FetchedMalRanking {
        provider: "anilist_mal_bridge".to_owned(),
        cached_at: Utc::now(),
        items,
    });
    arc.mal_ranking_cache
        .insert(kind, clamped_limit, Arc::clone(&ranking));
    Ok(ranking)
}

pub async fn fetch_mal_anime_by_id(arc: &Arcadia, mal_id: i64) -> Result<MalAnimeMetadata> {
    if let Some(cached) = arc.mal_ranking_cache.get_single(mal_id) {
        return Ok(cached);
    }

    if let Some(client_id) = arc
        .api
        .mal_client_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match fetch_mal_v2_single(&arc.http_client, client_id, mal_id).await {
            Ok(item) => {
                arc.mal_ranking_cache.insert_single(mal_id, item.clone());
                return Ok(item);
            }
            Err(Error::ExternalResourceNotFound(src)) => {
                return Err(Error::ExternalResourceNotFound(src));
            }
            Err(err) => log::warn!("MyAnimeList v2 single fetch failed, falling back: {err}"),
        }
    }

    if let Some(jikan_base) = arc
        .api
        .jikan_base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match fetch_jikan_single(&arc.http_client, jikan_base, mal_id).await {
            Ok(item) => {
                arc.mal_ranking_cache.insert_single(mal_id, item.clone());
                return Ok(item);
            }
            Err(Error::ExternalResourceNotFound(src)) => {
                return Err(Error::ExternalResourceNotFound(src));
            }
            Err(err) => log::warn!("Jikan v4 single fetch failed, falling back: {err}"),
        }
    }

    let item = fetch_anilist_by_mal_id(&arc.http_client, mal_id).await?;
    arc.mal_ranking_cache.insert_single(mal_id, item.clone());
    Ok(item)
}

// --- Official MyAnimeList API v2 ---

#[derive(Deserialize)]
struct MalV2RankingResponse {
    #[serde(default)]
    data: Vec<MalV2RankingItem>,
}

#[derive(Deserialize)]
struct MalV2RankingItem {
    node: MalV2AnimeNode,
    ranking: Option<MalV2Rank>,
}

#[derive(Deserialize)]
struct MalV2Rank {
    rank: Option<usize>,
}

#[derive(Deserialize)]
struct MalV2AnimeNode {
    id: i64,
    title: String,
    main_picture: Option<MalV2Picture>,
    alternative_titles: Option<MalV2AltTitles>,
    start_date: Option<String>,
    synopsis: Option<String>,
    mean: Option<f64>,
    rank: Option<usize>,
    media_type: Option<String>,
    num_episodes: Option<i32>,
    #[serde(default)]
    genres: Vec<MalNamedNode>,
    #[serde(default)]
    studios: Vec<MalNamedNode>,
}

#[derive(Deserialize)]
struct MalV2Picture {
    large: Option<String>,
    medium: Option<String>,
}

#[derive(Deserialize)]
struct MalV2AltTitles {
    en: Option<String>,
    ja: Option<String>,
    #[serde(default)]
    synonyms: Vec<String>,
}

#[derive(Deserialize)]
struct MalNamedNode {
    name: String,
}

fn parse_partial_iso_date(raw: Option<&str>) -> (Option<i32>, Option<NaiveDate>, bool) {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, None, false);
    };
    if let Ok(full) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return (Some(chrono::Datelike::year(&full)), Some(full), false);
    }
    let year = s
        .get(..4)
        .and_then(|y| y.parse::<i32>().ok())
        .filter(|&y| (1900..=2100).contains(&y));
    let date = year.and_then(|y| NaiveDate::from_ymd_opt(y, 1, 1));
    (year, date, date.is_some())
}

fn normalize_media_type(raw: Option<&str>) -> String {
    match raw
        .unwrap_or("special")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "special" | "tv_special" => "Special".to_owned(),
        "tv" => "TV".to_owned(),
        "movie" => "Movie".to_owned(),
        "ova" => "OVA".to_owned(),
        "ona" => "ONA".to_owned(),
        other => other.to_ascii_uppercase(),
    }
}

fn map_mal_v2_node(node: MalV2AnimeNode, fallback_rank: usize) -> MalAnimeMetadata {
    let (year, release_date, only_year_known) = parse_partial_iso_date(node.start_date.as_deref());
    let alt = node.alternative_titles;
    let title_english = alt
        .as_ref()
        .and_then(|a| a.en.clone())
        .filter(|s| is_valid_title_alias(s));
    let title_japanese = alt
        .as_ref()
        .and_then(|a| a.ja.clone())
        .filter(|s| is_valid_title_alias(s));
    let synonyms = alt
        .map(|a| {
            a.synonyms
                .into_iter()
                .filter(|s| is_valid_title_alias(s))
                .collect()
        })
        .unwrap_or_default();
    let cover_url = node
        .main_picture
        .and_then(|p| p.large.or(p.medium))
        .filter(|s| !s.is_empty());

    MalAnimeMetadata {
        mal_id: node.id,
        anilist_id: None,
        rank: node.rank.unwrap_or(fallback_rank),
        title: node.title,
        title_english,
        title_japanese,
        synonyms,
        media_type: normalize_media_type(node.media_type.as_deref()),
        episodes: node.num_episodes.filter(|&e| e > 0),
        score: node.mean,
        year,
        release_date,
        only_year_known,
        synopsis: node.synopsis.unwrap_or_default(),
        cover_url,
        banner_url: None,
        studios: node.studios.into_iter().map(|s| s.name).collect(),
        genres: node.genres.into_iter().map(|g| g.name).collect(),
        mal_url: format!("https://myanimelist.net/anime/{}", node.id),
    }
}

async fn fetch_mal_v2_ranking(
    client: &reqwest::Client,
    client_id: &str,
    kind: MalRankingKind,
    limit: usize,
) -> Result<Vec<MalAnimeMetadata>> {
    let url = format!(
        "{MAL_API_V2_BASE}/anime/ranking?ranking_type={}&limit={limit}&fields=id,title,main_picture,alternative_titles,start_date,synopsis,mean,rank,media_type,genres,num_episodes,studios",
        kind.as_str()
    );
    let resp = client
        .get(&url)
        .header("X-MAL-CLIENT-ID", client_id)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!(
                "MyAnimeList v2 request failed: {}",
                err.without_url()
            ))
        })?;
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "MyAnimeList v2 returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let parsed: MalV2RankingResponse = resp
        .json()
        .await
        .map_err(|err| Error::IntegrationFailed(format!("MyAnimeList v2 parse error: {err}")))?;
    Ok(parsed
        .data
        .into_iter()
        .enumerate()
        .map(|(idx, entry)| {
            let rank = entry
                .ranking
                .and_then(|r| r.rank)
                .unwrap_or_else(|| idx.saturating_add(1));
            let mut item = map_mal_v2_node(entry.node, rank);
            item.rank = idx.saturating_add(1);
            item
        })
        .collect())
}

async fn fetch_mal_v2_single(
    client: &reqwest::Client,
    client_id: &str,
    mal_id: i64,
) -> Result<MalAnimeMetadata> {
    let url = format!(
        "{MAL_API_V2_BASE}/anime/{mal_id}?fields=id,title,main_picture,alternative_titles,start_date,synopsis,mean,rank,media_type,genres,num_episodes,studios"
    );
    let resp = client
        .get(&url)
        .header("X-MAL-CLIENT-ID", client_id)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!(
                "MyAnimeList v2 request failed: {}",
                err.without_url()
            ))
        })?;
    if resp.status().as_u16() == 404 {
        return Err(Error::ExternalResourceNotFound("MyAnimeList"));
    }
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "MyAnimeList v2 returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let node: MalV2AnimeNode = resp
        .json()
        .await
        .map_err(|err| Error::IntegrationFailed(format!("MyAnimeList v2 parse error: {err}")))?;
    Ok(map_mal_v2_node(node, 1))
}

// --- Jikan REST API v4 ---

#[derive(Deserialize)]
struct JikanTopResponse {
    #[serde(default)]
    data: Vec<JikanAnime>,
}

#[derive(Deserialize)]
struct JikanSingleResponse {
    data: Option<JikanAnime>,
}

#[derive(Deserialize)]
struct JikanAnime {
    mal_id: i64,
    rank: Option<usize>,
    title: String,
    title_english: Option<String>,
    title_japanese: Option<String>,
    #[serde(default)]
    title_synonyms: Vec<String>,
    #[serde(rename = "type")]
    media_type: Option<String>,
    episodes: Option<i32>,
    score: Option<f64>,
    year: Option<i32>,
    synopsis: Option<String>,
    images: Option<JikanImages>,
    aired: Option<JikanAired>,
    #[serde(default)]
    studios: Vec<MalNamedNode>,
    #[serde(default)]
    genres: Vec<MalNamedNode>,
}

#[derive(Deserialize)]
struct JikanImages {
    jpg: Option<JikanImageSet>,
    webp: Option<JikanImageSet>,
}

#[derive(Deserialize)]
struct JikanImageSet {
    large_image_url: Option<String>,
    image_url: Option<String>,
}

#[derive(Deserialize)]
struct JikanAired {
    from: Option<String>,
}

fn map_jikan_anime(item: JikanAnime, fallback_rank: usize) -> MalAnimeMetadata {
    let (aired_year, release_date, only_year_known) =
        parse_partial_iso_date(item.aired.as_ref().and_then(|a| a.from.as_deref()));
    let year = item.year.or(aired_year);
    let (final_date, final_only_year) = match (release_date, year) {
        (Some(d), _) => (Some(d), only_year_known),
        (None, Some(y)) => (NaiveDate::from_ymd_opt(y, 1, 1), true),
        (None, None) => (None, false),
    };
    let cover_url = item.images.and_then(|imgs| {
        imgs.webp
            .and_then(|w| w.large_image_url.or(w.image_url))
            .or_else(|| imgs.jpg.and_then(|j| j.large_image_url.or(j.image_url)))
    });

    MalAnimeMetadata {
        mal_id: item.mal_id,
        anilist_id: None,
        rank: item.rank.unwrap_or(fallback_rank),
        title: fold_styled_unicode(&item.title),
        title_english: item.title_english.filter(|s| is_valid_title_alias(s)),
        title_japanese: item.title_japanese.filter(|s| is_valid_title_alias(s)),
        synonyms: item
            .title_synonyms
            .into_iter()
            .filter(|s| is_valid_title_alias(s))
            .collect(),
        media_type: normalize_media_type(item.media_type.as_deref()),
        episodes: item.episodes.filter(|&e| e > 0),
        score: item.score,
        year,
        release_date: final_date,
        only_year_known: final_only_year,
        synopsis: item.synopsis.unwrap_or_default(),
        cover_url,
        banner_url: None,
        studios: item.studios.into_iter().map(|s| s.name).collect(),
        genres: item.genres.into_iter().map(|g| g.name).collect(),
        mal_url: format!("https://myanimelist.net/anime/{}", item.mal_id),
    }
}

async fn fetch_jikan_ranking(
    client: &reqwest::Client,
    jikan_base: &str,
    kind: MalRankingKind,
    limit: usize,
) -> Result<Vec<MalAnimeMetadata>> {
    let base = jikan_base.trim_end_matches('/');
    let query = match kind {
        MalRankingKind::Special => format!("type=special&limit={limit}"),
        MalRankingKind::Tv => format!("type=tv&limit={limit}"),
        MalRankingKind::Movie => format!("type=movie&limit={limit}"),
        MalRankingKind::Ova => format!("type=ova&limit={limit}"),
        MalRankingKind::ByPopularity => format!("filter=bypopularity&limit={limit}"),
        MalRankingKind::All => format!("limit={limit}"),
    };
    let url = format!("{base}/top/anime?{query}");
    let resp = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!("Jikan v4 request failed: {}", err.without_url()))
        })?;
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "Jikan v4 returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let parsed: JikanTopResponse = resp
        .json()
        .await
        .map_err(|err| Error::IntegrationFailed(format!("Jikan v4 parse error: {err}")))?;
    Ok(parsed
        .data
        .into_iter()
        .enumerate()
        .map(|(idx, entry)| {
            let mut mapped = map_jikan_anime(entry, idx.saturating_add(1));
            mapped.rank = idx.saturating_add(1);
            mapped
        })
        .collect())
}

async fn fetch_jikan_single(
    client: &reqwest::Client,
    jikan_base: &str,
    mal_id: i64,
) -> Result<MalAnimeMetadata> {
    let base = jikan_base.trim_end_matches('/');
    let url = format!("{base}/anime/{mal_id}");
    let resp = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!("Jikan v4 request failed: {}", err.without_url()))
        })?;
    if resp.status().as_u16() == 404 {
        return Err(Error::ExternalResourceNotFound("MyAnimeList"));
    }
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "Jikan v4 returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let parsed: JikanSingleResponse = resp
        .json()
        .await
        .map_err(|err| Error::IntegrationFailed(format!("Jikan v4 parse error: {err}")))?;
    let item = parsed
        .data
        .ok_or(Error::ExternalResourceNotFound("MyAnimeList"))?;
    Ok(map_jikan_anime(item, 1))
}

// --- AniList idMal Bridge (Keyless Official Fallback) ---

#[derive(Deserialize)]
struct AniListSingleEnvelope {
    data: Option<AniListSingleData>,
}

#[derive(Deserialize)]
struct AniListSingleData {
    #[serde(rename = "Media")]
    media: Option<AniListMalNode>,
}

#[derive(Deserialize)]
struct AniListPageEnvelope {
    data: Option<AniListPageData>,
}

#[derive(Deserialize)]
struct AniListPageData {
    #[serde(rename = "Page")]
    page: Option<AniListPageNodes>,
}

#[derive(Deserialize)]
struct AniListPageNodes {
    #[serde(default)]
    media: Vec<AniListMalNode>,
}

#[derive(Deserialize)]
struct AniListMalNode {
    id: i64,
    #[serde(rename = "idMal")]
    id_mal: Option<i64>,
    format: Option<String>,
    episodes: Option<i32>,
    #[serde(rename = "averageScore")]
    average_score: Option<i32>,
    #[serde(rename = "meanScore")]
    mean_score: Option<i32>,
    title: AniListTitleNode,
    #[serde(default)]
    synonyms: Vec<String>,
    description: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(rename = "coverImage")]
    cover_image: Option<AniListCoverNode>,
    #[serde(rename = "bannerImage")]
    banner_image: Option<String>,
    #[serde(rename = "startDate")]
    start_date: Option<AniListDateNode>,
    studios: Option<AniListStudiosNode>,
}

#[derive(Deserialize)]
struct AniListTitleNode {
    romaji: Option<String>,
    english: Option<String>,
    native: Option<String>,
}

#[derive(Deserialize)]
struct AniListCoverNode {
    #[serde(rename = "extraLarge")]
    extra_large: Option<String>,
    large: Option<String>,
}

#[derive(Deserialize)]
struct AniListDateNode {
    year: Option<i32>,
    month: Option<u32>,
    day: Option<u32>,
}

#[derive(Deserialize)]
struct AniListStudiosNode {
    #[serde(default)]
    nodes: Vec<MalNamedNode>,
}

fn map_anilist_mal_node(node: AniListMalNode, mal_id: i64, rank: usize) -> MalAnimeMetadata {
    let title = node
        .title
        .romaji
        .or_else(|| node.title.english.clone())
        .or_else(|| node.title.native.clone())
        .unwrap_or_else(|| format!("MyAnimeList #{mal_id}"));
    let score = node
        .average_score
        .or(node.mean_score)
        .map(|s| f64::from(s) / 10.0);
    let year = node.start_date.as_ref().and_then(|d| d.year);
    let (release_date, only_year_known) = match node.start_date {
        Some(d) => match (d.year, d.month, d.day) {
            (Some(y), Some(m), Some(day)) => (NaiveDate::from_ymd_opt(y, m, day), false),
            (Some(y), _, _) => (NaiveDate::from_ymd_opt(y, 1, 1), true),
            _ => (None, false),
        },
        None => (None, false),
    };
    let synopsis = node
        .description
        .unwrap_or_default()
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<i>", "")
        .replace("</i>", "");
    let cover_url = node
        .cover_image
        .and_then(|c| c.extra_large.or(c.large))
        .filter(|s| !s.is_empty());
    let studios = node
        .studios
        .map(|s| s.nodes.into_iter().map(|n| n.name).collect())
        .unwrap_or_default();

    MalAnimeMetadata {
        mal_id,
        anilist_id: Some(node.id),
        rank,
        title: fold_styled_unicode(&title),
        title_english: node.title.english.filter(|s| is_valid_title_alias(s)),
        title_japanese: node.title.native.filter(|s| is_valid_title_alias(s)),
        synonyms: node
            .synonyms
            .into_iter()
            .filter(|s| is_valid_title_alias(s))
            .collect(),
        media_type: normalize_media_type(node.format.as_deref()),
        episodes: node.episodes.filter(|&e| e > 0),
        score,
        year,
        release_date,
        only_year_known,
        synopsis,
        cover_url,
        banner_url: node.banner_image.filter(|s| !s.is_empty()),
        studios,
        genres: node.genres,
        mal_url: format!("https://myanimelist.net/anime/{mal_id}"),
    }
}

async fn fetch_anilist_mal_ranking(
    client: &reqwest::Client,
    kind: MalRankingKind,
    limit: usize,
) -> Result<Vec<MalAnimeMetadata>> {
    let (format_var, sort_var) = match kind {
        MalRankingKind::Special => (Some("SPECIAL"), "SCORE_DESC"),
        MalRankingKind::Tv => (Some("TV"), "SCORE_DESC"),
        MalRankingKind::Movie => (Some("MOVIE"), "SCORE_DESC"),
        MalRankingKind::Ova => (Some("OVA"), "SCORE_DESC"),
        MalRankingKind::ByPopularity => (None, "POPULARITY_DESC"),
        MalRankingKind::All => (None, "SCORE_DESC"),
    };
    let per_page = (limit.saturating_mul(2)).clamp(10, 50);
    let body = serde_json::json!({
        "query": ANILIST_RANKING_QUERY,
        "variables": {
            "perPage": per_page,
            "format": format_var,
            "sort": [sort_var],
        },
    });
    let resp = client
        .post(ANILIST_GRAPHQL_URL)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!("AniList MAL bridge failed: {}", err.without_url()))
        })?;
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "AniList MAL bridge returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let parsed: AniListPageEnvelope = resp.json().await.map_err(|err| {
        Error::IntegrationFailed(format!("AniList MAL bridge parse error: {err}"))
    })?;
    let nodes = parsed
        .data
        .and_then(|d| d.page)
        .map(|p| p.media)
        .unwrap_or_default();

    let mut out = Vec::with_capacity(limit);
    for node in nodes {
        if let Some(mal_id) = node.id_mal {
            let rank = out.len().saturating_add(1);
            out.push(map_anilist_mal_node(node, mal_id, rank));
            if out.len() >= limit {
                break;
            }
        }
    }
    Ok(out)
}

async fn fetch_anilist_by_mal_id(
    client: &reqwest::Client,
    mal_id: i64,
) -> Result<MalAnimeMetadata> {
    let body = serde_json::json!({
        "query": ANILIST_BY_MAL_QUERY,
        "variables": { "malId": mal_id },
    });
    let resp = client
        .post(ANILIST_GRAPHQL_URL)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!("AniList MAL lookup failed: {}", err.without_url()))
        })?;
    if resp.status().as_u16() == 404 {
        return Err(Error::ExternalResourceNotFound("MyAnimeList"));
    }
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "AniList MAL lookup returned HTTP {}",
            resp.status().as_u16()
        )));
    }
    let parsed: AniListSingleEnvelope = resp.json().await.map_err(|err| {
        Error::IntegrationFailed(format!("AniList MAL lookup parse error: {err}"))
    })?;
    let node = parsed
        .data
        .and_then(|d| d.media)
        .ok_or(Error::ExternalResourceNotFound("MyAnimeList"))?;
    Ok(map_anilist_mal_node(node, mal_id, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_myanimelist_ids_and_urls() {
        assert_eq!(parse_mal_id("60022"), Some(60022));
        assert_eq!(
            parse_mal_id("https://myanimelist.net/anime/60022/One_Piece_Fan_Letter"),
            Some(60022)
        );
        assert_eq!(
            parse_mal_id("https://www.myanimelist.net/anime/51535"),
            Some(51535)
        );
        assert_eq!(parse_mal_id("https://myanimelist.net/manga/60022"), None);
        assert_eq!(parse_mal_id("https://evil.example/anime/60022"), None);
        assert_eq!(parse_mal_id("0"), None);
    }

    #[test]
    fn validates_ranking_kinds_and_maps_special_title_group() {
        assert_eq!(
            MalRankingKind::from_query_param(None).ok(),
            Some(MalRankingKind::Special)
        );
        assert_eq!(
            MalRankingKind::from_query_param(Some("ova")).ok(),
            Some(MalRankingKind::Ova)
        );
        assert!(MalRankingKind::from_query_param(Some("invalid")).is_err());

        let tg = mal_metadata_to_user_title_group(&MalAnimeMetadata {
            mal_id: 60022,
            anilist_id: Some(182469),
            rank: 1,
            title: "ONE PIECE FAN LETTER".to_owned(),
            title_english: Some("One Piece Fan Letter".to_owned()),
            title_japanese: Some("ONE PIECE FAN LETTER".to_owned()),
            synonyms: vec!["OP Fan Letter".to_owned()],
            media_type: "Special".to_owned(),
            episodes: Some(1),
            score: Some(8.90),
            year: Some(2024),
            release_date: NaiveDate::from_ymd_opt(2024, 10, 20),
            only_year_known: false,
            synopsis: "Special episode.".to_owned(),
            cover_url: Some("https://img.example/op.jpg".to_owned()),
            banner_url: Some("https://img.example/banner.jpg".to_owned()),
            studios: vec!["Toei Animation".to_owned()],
            genres: vec!["Action".to_owned(), "Adventure".to_owned()],
            mal_url: "https://myanimelist.net/anime/60022".to_owned(),
        });

        assert_eq!(tg.name, "ONE PIECE FAN LETTER");
        assert_eq!(tg.content_type, ContentType::TVShow);
        assert!(tg.tags.iter().any(|t| t == "especial"));
        assert!(tg.tags.iter().any(|t| t == "myanimelist"));
        assert!(
            tg.external_links
                .iter()
                .any(|l| l == "https://myanimelist.net/anime/60022")
        );
        assert!(tg.name_aliases.iter().any(|a| a == "One Piece Fan Letter"));
    }
}
