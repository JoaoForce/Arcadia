use actix_web::HttpResponse;
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::title_group::{ContentType, UserCreatedTitleGroup};
use chrono::NaiveDate;
use serde::Deserialize;

use crate::{
    Arcadia,
    handlers::scrapers::ExternalDBData,
    middlewares::auth_middleware::Authdata,
    services::external_db_service::{
        check_if_existing_title_group_with_link_exists, respond_with_scraped_data,
    },
};

const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";

const ANILIST_QUERY: &str = r#"
query ($id: Int!) {
  Media(id: $id, type: ANIME) {
    id
    idMal
    format
    status
    episodes
    siteUrl
    title { romaji english native }
    synonyms
    description(asHtml: false)
    genres
    coverImage { extraLarge large }
    bannerImage
    startDate { year month day }
    countryOfOrigin
    studios(isMain: true) { nodes { name } }
  }
}
"#;

#[derive(Deserialize)]
struct AniListResponse {
    data: Option<AniListData>,
}

#[derive(Deserialize)]
struct AniListData {
    #[serde(rename = "Media")]
    media: Option<AniListMedia>,
}

#[derive(Deserialize)]
struct AniListMedia {
    id: i64,
    #[serde(rename = "idMal")]
    id_mal: Option<i64>,
    format: Option<String>,
    #[serde(rename = "siteUrl")]
    site_url: Option<String>,
    title: AniListTitle,
    #[serde(default)]
    synonyms: Vec<String>,
    description: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(rename = "coverImage")]
    cover_image: Option<AniListCover>,
    #[serde(rename = "bannerImage")]
    banner_image: Option<String>,
    #[serde(rename = "startDate")]
    start_date: Option<AniListDate>,
    #[serde(rename = "countryOfOrigin")]
    country_of_origin: Option<String>,
    studios: Option<AniListStudios>,
}

#[derive(Deserialize)]
struct AniListTitle {
    romaji: Option<String>,
    english: Option<String>,
    native: Option<String>,
}

#[derive(Deserialize)]
struct AniListCover {
    #[serde(rename = "extraLarge")]
    extra_large: Option<String>,
    large: Option<String>,
}

#[derive(Deserialize)]
struct AniListDate {
    year: Option<i32>,
    month: Option<u32>,
    day: Option<u32>,
}

#[derive(Deserialize)]
struct AniListStudios {
    #[serde(default)]
    nodes: Vec<AniListStudioNode>,
}

#[derive(Deserialize)]
struct AniListStudioNode {
    name: String,
}

/// Parses an AniList numeric ID or URL (`https://anilist.co/anime/154587/...`).
pub fn parse_anilist_id(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if let Ok(id) = trimmed.parse::<i64>() {
        return (id > 0).then_some(id);
    }
    let parsed = reqwest::Url::parse(trimmed).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host != "anilist.co" && host != "www.anilist.co" {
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

fn map_anilist_media(media: AniListMedia) -> ExternalDBData {
    let primary_name = media
        .title
        .romaji
        .clone()
        .or_else(|| media.title.english.clone())
        .or_else(|| media.title.native.clone())
        .unwrap_or_else(|| format!("AniList Anime #{}", media.id));

    let mut name_aliases = Vec::new();
    for candidate in [media.title.english, media.title.native]
        .into_iter()
        .flatten()
        .chain(media.synonyms)
    {
        let clean = candidate.trim().to_owned();
        if !clean.is_empty() && clean != primary_name && !name_aliases.contains(&clean) {
            name_aliases.push(clean);
        }
    }

    let content_type = match media.format.as_deref() {
        Some("MOVIE") => ContentType::Movie,
        _ => ContentType::TVShow,
    };

    let (original_release_date, only_year_known) = match media.start_date {
        Some(d) => match (d.year, d.month, d.day) {
            (Some(y), Some(m), Some(day)) => (NaiveDate::from_ymd_opt(y, m, day), false),
            (Some(y), _, _) => (NaiveDate::from_ymd_opt(y, 1, 1), true),
            _ => (None, false),
        },
        None => (None, false),
    };

    let mut covers = Vec::new();
    if let Some(cover) = media.cover_image
        && let Some(url) = cover.extra_large.or(cover.large)
    {
        covers.push(url);
    }
    let screenshots = media.banner_image.into_iter().collect();

    let mut external_links = vec![
        media
            .site_url
            .unwrap_or_else(|| format!("https://anilist.co/anime/{}", media.id)),
    ];
    if let Some(mal_id) = media.id_mal {
        external_links.push(format!("https://myanimelist.net/anime/{mal_id}"));
    }

    let mut tags: Vec<String> = media
        .genres
        .into_iter()
        .map(|g| g.trim().to_ascii_lowercase())
        .filter(|g| !g.is_empty())
        .collect();
    tags.push("anime".to_owned());
    if let Some(fmt) = media.format {
        tags.push(fmt.to_ascii_lowercase());
    }
    if let Some(studios) = media.studios {
        for s in studios.nodes {
            let clean = s.name.trim().to_ascii_lowercase();
            if !clean.is_empty() {
                tags.push(clean);
            }
        }
    }
    tags.sort();
    tags.dedup();

    let description = media
        .description
        .unwrap_or_default()
        .replace("<br>", "\n")
        .replace("<br/>", "\n");

    ExternalDBData {
        title_group: Some(UserCreatedTitleGroup {
            name: primary_name,
            name_aliases,
            description,
            original_language: None,
            country_from: media.country_of_origin,
            covers,
            external_links,
            trailers: Vec::new(),
            category: None,
            content_type,
            tags,
            tagline: None,
            platform: None,
            original_release_date,
            original_release_date_only_year_known: only_year_known,
            affiliated_artists: Vec::new(),
            series_id: None,
            screenshots,
            master_group_id: None,
        }),
        edition_group: None,
        affiliated_artists: Vec::new(),
        existing_title_group_id: None,
    }
}

/// Fetches anime metadata from AniList's official public GraphQL API.
pub async fn exec(url_or_id: &str, arc: &Arcadia, user: Authdata) -> Result<HttpResponse> {
    let Some(id) = parse_anilist_id(url_or_id) else {
        return Err(Error::NzbInvalid(
            "invalid AniList anime URL or numeric ID".to_owned(),
        ));
    };

    let canonical_url = format!("https://anilist.co/anime/{id}");
    if let Some(existing) =
        check_if_existing_title_group_with_link_exists(&arc.pool, &canonical_url).await?
    {
        return Ok(existing);
    }

    let body = serde_json::json!({
        "query": ANILIST_QUERY,
        "variables": { "id": id },
    });

    let resp = arc
        .http_client
        .post(ANILIST_GRAPHQL_URL)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|err| {
            Error::IntegrationFailed(format!("AniList request failed: {}", err.without_url()))
        })?;

    if resp.status().as_u16() == 404 {
        return Err(Error::ExternalResourceNotFound("AniList"));
    }
    if !resp.status().is_success() {
        return Err(Error::IntegrationFailed(format!(
            "AniList returned HTTP {}",
            resp.status().as_u16()
        )));
    }

    let payload: AniListResponse = resp
        .json()
        .await
        .map_err(|err| Error::IntegrationFailed(format!("AniList response parse error: {err}")))?;

    let media = payload
        .data
        .and_then(|d| d.media)
        .ok_or(Error::ExternalResourceNotFound("AniList"))?;

    let mapped = map_anilist_media(media);
    respond_with_scraped_data(&arc.pool, arc.rehost_image_host(), user.sub, mapped).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_anilist_ids_and_urls() {
        assert_eq!(parse_anilist_id("154587"), Some(154587));
        assert_eq!(
            parse_anilist_id("https://anilist.co/anime/154587/Sousou-no-Frieren/"),
            Some(154587)
        );
        assert_eq!(parse_anilist_id("https://evil.example/anime/123"), None);
        assert_eq!(parse_anilist_id("https://anilist.co/manga/123"), None);
        assert_eq!(parse_anilist_id("0"), None);
    }

    #[test]
    fn maps_anilist_media_preserving_aliases_and_links() {
        let data = map_anilist_media(AniListMedia {
            id: 154587,
            id_mal: Some(52991),
            format: Some("TV".to_owned()),
            site_url: None,
            title: AniListTitle {
                romaji: Some("Sousou no Frieren".to_owned()),
                english: Some("Frieren: Beyond Journey's End".to_owned()),
                native: Some("葬送のフリーレン".to_owned()),
            },
            synonyms: vec!["Frieren".to_owned()],
            description: Some("Line 1<br>Line 2".to_owned()),
            genres: vec!["Adventure".to_owned(), "Fantasy".to_owned()],
            cover_image: Some(AniListCover {
                extra_large: Some("https://img.example/cover.jpg".to_owned()),
                large: None,
            }),
            banner_image: Some("https://img.example/banner.jpg".to_owned()),
            start_date: Some(AniListDate {
                year: Some(2023),
                month: Some(9),
                day: Some(29),
            }),
            country_of_origin: Some("JP".to_owned()),
            studios: Some(AniListStudios {
                nodes: vec![AniListStudioNode {
                    name: "MADHOUSE".to_owned(),
                }],
            }),
        });

        let tg = data.title_group.as_ref();
        assert!(tg.is_some());
        if let Some(tg) = tg {
            assert_eq!(tg.name, "Sousou no Frieren");
            assert_eq!(tg.content_type, ContentType::TVShow);
            assert!(tg.tags.iter().any(|t| t == "anime"));
            assert!(tg.tags.iter().any(|t| t == "madhouse"));
            assert!(tg.external_links.iter().any(|u| u.contains("52991")));
            assert_eq!(tg.description, "Line 1\nLine 2");
        }
    }
}
