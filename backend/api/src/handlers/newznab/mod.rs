use actix_web::{
    HttpRequest, HttpResponse,
    http::header::{Charset, ContentDisposition, DispositionParam, DispositionType, ExtendedValue},
    web::{Data, Query, ServiceConfig, get, resource},
};
use arcadia_common::nzb::{
    ERR_INCORRECT_CREDENTIALS, ERR_INCORRECT_PARAMETER, ERR_INSUFFICIENT_PRIVILEGES,
    ERR_MISSING_PARAMETER, ERR_NO_SUCH_FUNCTION, ERR_NO_SUCH_ITEM, ERR_REQUEST_LIMIT_REACHED,
    NewznabItem, NzbLimits, build_caps_xml, build_error_xml, build_rss_xml, category_name,
    decompress_nzb_if_gzip, sanitize_download_filename,
};
use arcadia_storage::models::{
    nzb::{NzbReleaseStatus, SearchNzbQuery},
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

fn server_base_url(arc: &Arcadia) -> String {
    arc.api
        .frontend_url
        .as_str()
        .trim_end_matches('/')
        .to_owned()
}

/// Dispatches Newznab operations (`t=caps|search|tvsearch|movie|music|book|get`).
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

    let base_url = server_base_url(&arc);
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

    let Ok((user_id, api_key_id, scopes)) = arc.pool.find_api_key_auth_for_newznab(api_key).await
    else {
        return newznab_error(ERR_INCORRECT_CREDENTIALS, "Incorrect user credentials");
    };

    if !scopes.contains(&APIKeyScope::Nzb) && !scopes.contains(&APIKeyScope::Torrents) {
        return newznab_error(
            ERR_INSUFFICIENT_PRIVILEGES,
            "API key lacks required 'nzb' scope",
        );
    }

    if let Some(policy) = &arc.rate_limit_policy {
        let decision = policy.check(
            &crate::middlewares::rate_limit::RateLimitSubject::User(user_id),
            req.path(),
            Some(arcadia_storage::models::arcadia_settings::HttpMethod::Get),
        );
        if matches!(
            decision,
            crate::middlewares::rate_limit::RateLimitDecision::Rejected { .. }
        ) {
            return newznab_error(ERR_REQUEST_LIMIT_REACHED, "Request limit reached");
        }
    }

    match op.as_str() {
        "get" => handle_get(&query, &arc, user_id, api_key_id).await,
        "search" | "tvsearch" | "movie" | "music" | "book" => {
            handle_search(&op, &query, &arc, &base_url, &server_title, api_key).await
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

    let can_download = arc
        .pool
        .user_has_permission(user_id, &UserPermission::DownloadNzb)
        .await
        .unwrap_or(false);
    if !can_download {
        return newznab_error(
            ERR_INSUFFICIENT_PRIVILEGES,
            "Account lacks download_nzb permission",
        );
    }

    let Ok(payload) = arc
        .pool
        .get_nzb_release_for_download(id, user_id, Some(api_key_id), "newznab", true)
        .await
    else {
        return newznab_error(ERR_NO_SUCH_ITEM, "No such item");
    };

    let Ok((xml_bytes, _)) = decompress_nzb_if_gzip(&payload.nzb_payload_gz, &NzbLimits::default())
    else {
        return newznab_error(ERR_NO_SUCH_ITEM, "Stored NZB payload is unreadable");
    };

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

    HttpResponse::Ok()
        .insert_header(("Content-Type", "application/x-nzb"))
        .insert_header(cd)
        .body(xml_bytes)
}

async fn handle_search(
    op: &str,
    query: &NewznabQuery,
    arc: &Arcadia,
    base_url: &str,
    server_title: &str,
    api_key: &str,
) -> HttpResponse {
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
        return newznab_error(ERR_INCORRECT_PARAMETER, "Invalid search query");
    };

    let encoded_key: String = url::form_urlencoded::byte_serialize(api_key.as_bytes()).collect();
    let items: Vec<NewznabItem> = results
        .items
        .into_iter()
        .map(|row| NewznabItem {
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
            season: row.season.map(i32::from),
            episode: row.episode.or(row.absolute_episode).map(i32::from),
            language: row.languages.first().cloned(),
            grabs: row.grab_count,
            files: row.file_count,
        })
        .collect();

    xml_response(build_rss_xml(
        server_title,
        base_url,
        results.offset,
        results.total,
        &items,
    ))
}
