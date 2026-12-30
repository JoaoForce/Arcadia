use actix_web::{
    HttpRequest, HttpResponse,
    http::header::{Charset, ContentDisposition, DispositionParam, DispositionType, ExtendedValue},
    web::{Data, Query, ServiceConfig, get, resource},
};
use arcadia_common::{
    metrics::{record_nzb_download, record_nzb_search, record_nzb_security_rejection},
    nzb::{
        ERR_INCORRECT_CREDENTIALS, ERR_INCORRECT_PARAMETER, ERR_INSUFFICIENT_PRIVILEGES,
        ERR_MISSING_PARAMETER, ERR_NO_SUCH_FUNCTION, ERR_NO_SUCH_ITEM, ERR_REQUEST_LIMIT_REACHED,
        NewznabItem, NzbLimits, build_caps_xml, build_error_xml, build_rss_xml, category_name,
        decompress_nzb_if_gzip, sanitize_download_filename,
    },
};
use arcadia_storage::models::{
    nzb::{NzbReleaseStatus, NzbReleaseSummary, SearchNzbQuery},
    user::{APIKeyScope, UserPermission},
};
use serde::Deserialize;

use crate::Arcadia;

const DEFAULT_NEWZNAB_LIMIT: u32 = 50;
const MAX_NEWZNAB_LIMIT: u32 = 100;

#[derive(Debug, Default, Deserialize)]
pub struct NewznabQuery {
    pub t: Option<String>,
    pub apikey: Option<String>,
    pub q: Option<String>,
    pub cat: Option<String>,
    pub group: Option<String>,
    pub imdbid: Option<String>,
    pub tmdbid: Option<String>,
    pub tvdbid: Option<String>,
    pub anidbid: Option<String>,
    pub season: Option<i16>,
    pub ep: Option<i16>,
    pub maxage: Option<i32>,
    pub offset: Option<i64>,
    pub limit: Option<i64>,
    pub id: Option<i64>,
}

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(resource("").route(get().to(dispatch)));
}

fn xml_response(body: String) -> HttpResponse {
    HttpResponse::Ok()
        .content_type("application/xml; charset=utf-8")
        .body(body)
}

fn newznab_error(code: i32, desc: &str) -> HttpResponse {
    xml_response(build_error_xml(code, desc))
}

fn server_base_url(_req: &HttpRequest, arc: &Arcadia) -> String {
    // Always derive RSS/download links from configured frontend_url to prevent Host header poisoning.
    arc.api
        .frontend_url
        .as_str()
        .trim_end_matches('/')
        .to_owned()
}

fn newznab_unavailable() -> HttpResponse {
    HttpResponse::ServiceUnavailable()
        .content_type("application/xml; charset=utf-8")
        .body(build_error_xml(900, "Service temporarily unavailable"))
}

fn summary_to_newznab_item(
    row: NzbReleaseSummary,
    base_url: &str,
    encoded_key: &str,
) -> NewznabItem {
    NewznabItem {
        guid: row.guid,
        title: row.release_name,
        download_url: format!(
            "{base_url}/api/newznab?t=get&id={}&apikey={encoded_key}",
            row.id
        ),
        details_url: format!("{base_url}/nzb/{}", row.id),
        pub_date_rfc2822: row.created_at.to_rfc2822(),
        category_id: row.newznab_category_id,
        category_name: category_name(row.newznab_category_id).to_owned(),
        size_bytes: u64::try_from(row.total_size_bytes).unwrap_or(0),
        group: row.primary_group,
        poster: row.poster,
        imdb_id: row.imdb_id,
        tmdb_id: row.tmdb_id,
        tvdb_id: row.tvdb_id,
        anidb_id: row.anidb_id,
        mal_id: row.mal_id,
        anilist_id: row.anilist_id,
        season: row.season.map(i32::from),
        episode: row.episode.or(row.absolute_episode).map(i32::from),
        languages: row.languages,
        password_present: row.password_present,
        grabs: row.grab_count,
        files: row.file_count,
    }
}

/// Dispatches Newznab operations (`t=caps|search|tvsearch|movie|music|book|details|getnfo|get`).
///
/// NOTE: Never logs `query.apikey` in any branch or error message.
pub async fn dispatch(
    req: HttpRequest,
    query: Query<NewznabQuery>,
    arc: Data<Arcadia>,
) -> HttpResponse {
    let op = query
        .t
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    if op.is_empty() {
        return newznab_error(ERR_MISSING_PARAMETER, "Missing function parameter 't'");
    }

    let base_url = server_base_url(&req, &arc);
    let server_title = arc.tracker.name.clone();

    if op == "caps" {
        return xml_response(build_caps_xml(
            &server_title,
            &base_url,
            DEFAULT_NEWZNAB_LIMIT,
            MAX_NEWZNAB_LIMIT,
        ));
    }

    let Some(api_key) = query
        .apikey
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return newznab_error(ERR_INCORRECT_CREDENTIALS, "Missing API key");
    };

    let (user_id, api_key_id, scopes) = match arc.pool.find_api_key_auth_for_newznab(api_key).await
    {
        Ok(auth) => auth,
        Err(arcadia_common::error::Error::InvalidAPIKeyOrBanned) => {
            record_nzb_security_rejection("invalid_api_key");
            return newznab_error(ERR_INCORRECT_CREDENTIALS, "Incorrect user credentials");
        }
        Err(_) => return newznab_unavailable(),
    };

    if !scopes.contains(&APIKeyScope::Nzb) && !scopes.contains(&APIKeyScope::Torrents) {
        record_nzb_security_rejection("missing_scope");
        return newznab_error(
            ERR_INSUFFICIENT_PRIVILEGES,
            "API key lacks required 'nzb' scope",
        );
    }

    if let Some(policy) = &arc.rate_limit_policy {
        let decision = policy.check(
            &crate::middlewares::rate_limit::RateLimitSubject::User(user_id),
            "/api/newznab",
            Some(arcadia_storage::models::arcadia_settings::HttpMethod::Get),
        );
        if matches!(
            decision,
            crate::middlewares::rate_limit::RateLimitDecision::Rejected { .. }
        ) {
            record_nzb_security_rejection("rate_limit");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached");
        }
    }

    match op.as_str() {
        "get" => handle_get(&query, &arc, user_id, api_key_id).await,
        "getnfo" => handle_getnfo(&query, &arc, api_key_id).await,
        "details" => {
            handle_details(&query, &arc, &base_url, &server_title, api_key, api_key_id).await
        }
        "search" | "tvsearch" | "movie" | "music" | "book" => {
            handle_search(
                &op,
                &query,
                &arc,
                &base_url,
                &server_title,
                api_key,
                api_key_id,
            )
            .await
        }
        _ => newznab_error(ERR_NO_SUCH_FUNCTION, "No such function"),
    }
}

async fn handle_get(
    query: &NewznabQuery,
    arc: &Arcadia,
    user_id: i32,
    api_key_id: i64,
) -> HttpResponse {
    let Some(id) = query.id.filter(|&v| v > 0) else {
        return newznab_error(ERR_INCORRECT_PARAMETER, "Missing or invalid 'id' parameter");
    };

    let Ok(can_download) = arc
        .pool
        .user_has_permission(user_id, &UserPermission::DownloadNzb)
        .await
    else {
        return newznab_unavailable();
    };
    if !can_download {
        record_nzb_security_rejection("missing_permission");
        return newznab_error(
            ERR_INSUFFICIENT_PRIVILEGES,
            "Account lacks download_nzb permission",
        );
    }

    // Pre-check quota BEFORE reading/decompressing up to 64 MiB from DB.
    match arc.pool.has_api_key_quota_remaining(api_key_id, true).await {
        Ok(true) => {}
        Ok(false) => {
            record_nzb_security_rejection("daily_download_quota");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Download limit reached");
        }
        Err(_) => return newznab_unavailable(),
    }

    // Load and validate payload BEFORE consuming quota or incrementing grab_count.
    let payload = match arc.pool.get_nzb_release_payload(id, true).await {
        Ok(p) => p,
        Err(arcadia_common::error::Error::NzbNotFound) => {
            return newznab_error(ERR_NO_SUCH_ITEM, "No such item");
        }
        Err(_) => return newznab_unavailable(),
    };

    let Ok((xml_bytes, _)) = decompress_nzb_if_gzip(&payload.nzb_payload_gz, &NzbLimits::default())
    else {
        return newznab_error(ERR_NO_SUCH_ITEM, "Stored NZB payload is unreadable");
    };

    match arc
        .pool
        .check_and_increment_api_key_quota(api_key_id, true)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            record_nzb_security_rejection("daily_download_quota");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Download limit reached");
        }
        Err(_) => return newznab_unavailable(),
    }

    let _ = arc
        .pool
        .record_nzb_download(id, user_id, Some(api_key_id), "newznab")
        .await;

    let safe_name = sanitize_download_filename(&payload.release_name, "release", "nzb");
    let cd = ContentDisposition {
        disposition: DispositionType::Attachment,
        parameters: vec![
            DispositionParam::Filename(safe_name.clone()),
            DispositionParam::FilenameExt(ExtendedValue {
                charset: Charset::Ext(String::from("UTF-8")),
                language_tag: None,
                value: safe_name.into_bytes(),
            }),
        ],
    };

    record_nzb_download("newznab");
    HttpResponse::Ok()
        .insert_header(("Content-Type", "application/x-nzb"))
        .insert_header(cd)
        .body(xml_bytes)
}

async fn handle_getnfo(query: &NewznabQuery, arc: &Arcadia, api_key_id: i64) -> HttpResponse {
    let Some(id) = query.id.filter(|&v| v > 0) else {
        return newznab_error(ERR_INCORRECT_PARAMETER, "Missing or invalid 'id' parameter");
    };
    let nfo = match arc.pool.get_nzb_nfo_for_newznab(id).await {
        Ok(Some(nfo)) => nfo,
        Ok(None) => return newznab_error(ERR_NO_SUCH_ITEM, "No such item"),
        Err(_) => return newznab_unavailable(),
    };
    match arc
        .pool
        .check_and_increment_api_key_quota(api_key_id, false)
        .await
    {
        Ok(true) => HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .body(nfo),
        Ok(false) => {
            record_nzb_security_rejection("daily_search_quota");
            newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached")
        }
        Err(_) => newznab_unavailable(),
    }
}

async fn handle_details(
    query: &NewznabQuery,
    arc: &Arcadia,
    base_url: &str,
    server_title: &str,
    api_key: &str,
    api_key_id: i64,
) -> HttpResponse {
    let Some(id) = query.id.filter(|&v| v > 0) else {
        return newznab_error(ERR_INCORRECT_PARAMETER, "Missing or invalid 'id' parameter");
    };
    let row = match arc.pool.get_nzb_summary_for_newznab(id).await {
        Ok(Some(row)) => row,
        Ok(None) => return newznab_error(ERR_NO_SUCH_ITEM, "No such item"),
        Err(_) => return newznab_unavailable(),
    };
    match arc
        .pool
        .check_and_increment_api_key_quota(api_key_id, false)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            record_nzb_security_rejection("daily_search_quota");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached");
        }
        Err(_) => return newznab_unavailable(),
    }
    let encoded_key: String = url::form_urlencoded::byte_serialize(api_key.as_bytes()).collect();
    let item = summary_to_newznab_item(row, base_url, &encoded_key);
    record_nzb_search("newznab_details");
    xml_response(build_rss_xml(server_title, base_url, 0, 1, &[item]))
}

async fn handle_search(
    op: &str,
    query: &NewznabQuery,
    arc: &Arcadia,
    base_url: &str,
    server_title: &str,
    api_key: &str,
    api_key_id: i64,
) -> HttpResponse {
    match arc
        .pool
        .has_api_key_quota_remaining(api_key_id, false)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            record_nzb_security_rejection("daily_search_quota");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached");
        }
        Err(_) => return newznab_unavailable(),
    }

    let default_cat = match op {
        "tvsearch" => Some(5000),
        "movie" => Some(2000),
        "music" => Some(3000),
        "book" => Some(7000),
        _ => None,
    };

    let cat_param = query
        .cat
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let search = SearchNzbQuery {
        q: query.q.clone(),
        category_id: if cat_param.is_some() {
            None
        } else {
            default_cat
        },
        categories: cat_param,
        group: query.group.clone(),
        imdb_id: query.imdbid.clone(),
        tmdb_id: query.tmdbid.clone(),
        tvdb_id: query.tvdbid.clone(),
        anidb_id: query.anidbid.clone(),
        season: query.season,
        episode: query.ep,
        status: Some(NzbReleaseStatus::Approved),
        max_age_days: query.maxage.filter(|&d| d > 0),
        offset: query.offset,
        limit: query.limit,
        ..SearchNzbQuery::default()
    };

    let Ok(results) = arc
        .pool
        .search_nzb_releases(
            &search,
            i64::from(DEFAULT_NEWZNAB_LIMIT),
            i64::from(MAX_NEWZNAB_LIMIT),
        )
        .await
    else {
        return newznab_unavailable();
    };

    match arc
        .pool
        .check_and_increment_api_key_quota(api_key_id, false)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            record_nzb_security_rejection("daily_search_quota");
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached");
        }
        Err(_) => return newznab_unavailable(),
    }

    let encoded_key: String = url::form_urlencoded::byte_serialize(api_key.as_bytes()).collect();
    let items: Vec<NewznabItem> = results
        .items
        .into_iter()
        .map(|row| summary_to_newznab_item(row, base_url, &encoded_key))
        .collect();

    record_nzb_search("newznab");
    xml_response(build_rss_xml(
        server_title,
        base_url,
        results.offset,
        results.total,
        &items,
    ))
}
