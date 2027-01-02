use actix_web::HttpResponse;
use arcadia_common::error::{Error, Result};

use crate::{
    Arcadia,
    handlers::scrapers::ExternalDBData,
    middlewares::auth_middleware::Authdata,
    services::{
        external_db_service::{
            check_if_existing_title_group_with_link_exists, respond_with_scraped_data,
        },
        mal_service::{fetch_mal_anime_by_id, mal_metadata_to_user_title_group, parse_mal_id},
    },
};

/// Fetches anime metadata for a MyAnimeList URL (`https://myanimelist.net/anime/{id}`) or ID.
pub async fn exec(url_or_id: &str, arc: &Arcadia, user: Authdata) -> Result<HttpResponse> {
    let Some(mal_id) = parse_mal_id(url_or_id) else {
        return Err(Error::NzbInvalid(
            "invalid MyAnimeList anime URL or numeric ID".to_owned(),
        ));
    };

    let canonical_url = format!("https://myanimelist.net/anime/{mal_id}");
    if let Some(existing) =
        check_if_existing_title_group_with_link_exists(&arc.pool, &canonical_url).await?
    {
        return Ok(existing);
    }

    let item = fetch_mal_anime_by_id(arc, mal_id).await?;
    let mapped = ExternalDBData {
        title_group: Some(mal_metadata_to_user_title_group(&item)),
        edition_group: None,
        affiliated_artists: Vec::new(),
        existing_title_group_id: None,
    };
    respond_with_scraped_data(&arc.pool, arc.rehost_image_host(), user.sub, mapped).await
}
