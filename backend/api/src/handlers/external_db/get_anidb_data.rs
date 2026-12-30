use actix_web::HttpResponse;
use arcadia_common::error::{Error, Result};

use crate::{
    Arcadia,
    handlers::scrapers::ExternalDBData,
    middlewares::auth_middleware::Authdata,
    services::{
        anime_hub_service::{
            build_user_title_group_from_resolved, parse_anidb_id,
            resolve_and_optionally_import_anime,
        },
        external_db_service::{
            check_if_existing_title_group_with_link_exists, respond_with_scraped_data,
        },
    },
};

/// Fetches unified anime metadata from AniDB (`https://anidb.net/anime/{aid}` or numeric AID)
/// cross-referenced with AniList and MyAnimeList.
pub async fn exec(url_or_id: &str, arc: &Arcadia, user: Authdata) -> Result<HttpResponse> {
    let Some(aid) = parse_anidb_id(url_or_id) else {
        return Err(Error::NzbInvalid(
            "invalid AniDB anime URL or numeric AID".to_owned(),
        ));
    };

    let canonical_url = format!("https://anidb.net/anime/{aid}");
    if let Some(existing) =
        check_if_existing_title_group_with_link_exists(&arc.pool, &canonical_url).await?
    {
        return Ok(existing);
    }

    let resolved =
        resolve_and_optionally_import_anime(arc, &canonical_url, false, Some(user.sub)).await?;
    if let Some(existing_tg_id) = resolved.title_group_id {
        return Ok(HttpResponse::Ok().json(ExternalDBData {
            title_group: None,
            edition_group: None,
            affiliated_artists: Vec::new(),
            existing_title_group_id: Some(existing_tg_id),
        }));
    }

    let release_date = resolved
        .release_date
        .as_deref()
        .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
    let tg = build_user_title_group_from_resolved(
        arc,
        &resolved.canonical_title,
        &resolved.aliases,
        &resolved.synopsis,
        &resolved.format_kind,
        resolved.mal_score,
        resolved.anidb_score,
        &resolved.studios,
        &resolved.tags,
        &resolved.external_links,
        resolved.cover_url.as_deref(),
        resolved.banner_url.as_deref(),
        release_date,
        resolved.only_year_known,
    )
    .await?;

    let mapped = ExternalDBData {
        title_group: Some(tg),
        edition_group: None,
        affiliated_artists: Vec::new(),
        existing_title_group_id: None,
    };
    respond_with_scraped_data(&arc.pool, arc.rehost_image_host(), user.sub, mapped).await
}
