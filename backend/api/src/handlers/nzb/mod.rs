pub mod completeness;
mod discovery;
pub mod mal;
pub mod quality;

use actix_multipart::form::{MultipartForm, bytes::Bytes, text::Text};
use actix_web::{
    HttpRequest, HttpResponse,
    http::header::{Charset, ContentDisposition, DispositionParam, DispositionType, ExtendedValue},
    web::{Data, Json, Path, Query, ServiceConfig, delete, get, post, put, resource},
};
use arcadia_common::{
    error::{Error, Result},
    metrics::{
        record_nzb_download, record_nzb_search, record_nzb_security_rejection, record_nzb_upload,
    },
    nzb::{
        CAT_OTHER, NzbLimits, compress_nzb_gzip, decompress_nzb_if_gzip, nfo_indicates_ptbr_audio,
        parse_nzb_xml, parse_release_name, sanitize_download_filename,
    },
};
use arcadia_storage::models::{
    nzb::{
        ModerateNzbReleaseRequest, NewNzbRelease, NewNzbReleaseFile, NzbAnimeWatchlistRow,
        NzbDownloadHistoryRow, NzbImportJobRow, NzbImportJobStatus, NzbIntegrationEvent,
        NzbIntegrationRow, NzbPushTargetRow, NzbReleaseDetail, NzbReleaseStatus, NzbReleaseSummary,
        NzbSearchResponse, NzbStatsResponse, SearchNzbQuery, UpdateNzbReleaseRequest,
        UpsertAnimeWatchlistRequest, UpsertNzbIntegrationRequest,
    },
    user::UserPermission,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::nzb_integrations::{
        HealthCheckTarget, INTEGRATION_SECRET_ENV_PREFIX, IntegrationCheckResult, PushNzbTarget,
        WebhookTarget, check_integration_health, is_supported_integration_kind,
        is_valid_secret_env_key, push_nzb_to_nzbget, push_nzb_to_sabnzbd, send_webhook_event,
        validate_outbound_url,
    },
};

#[derive(MultipartForm, ToSchema)]
pub struct UploadNzbForm {
    #[multipart(limit = "16MB")]
    #[schema(value_type = String, format = Binary)]
    pub nzb_file: Bytes,
    #[multipart(limit = "1MB")]
    #[schema(value_type = Option<String>, format = Binary)]
    pub nfo_file: Option<Bytes>,
    #[schema(value_type = Option<String>)]
    pub release_name: Option<Text<String>>,
    #[schema(value_type = Option<i32>)]
    pub category_id: Option<Text<i32>>,
    #[schema(value_type = Option<i32>)]
    pub title_group_id: Option<Text<i32>>,
    #[schema(value_type = Option<i32>)]
    pub edition_group_id: Option<Text<i32>>,
    #[schema(value_type = Option<String>)]
    pub imdb_id: Option<Text<String>>,
    #[schema(value_type = Option<String>)]
    pub tmdb_id: Option<Text<String>>,
    #[schema(value_type = Option<String>)]
    pub tvdb_id: Option<Text<String>>,
    #[schema(value_type = Option<String>)]
    pub anidb_id: Option<Text<String>>,
    #[schema(value_type = Option<String>)]
    pub anilist_id: Option<Text<String>>,
    #[schema(value_type = Option<String>)]
    pub mal_id: Option<Text<String>>,
    #[schema(value_type = Option<bool>)]
    pub anonymous: Option<Text<bool>>,
}

#[derive(MultipartForm, ToSchema)]
pub struct BatchImportNzbForm {
    #[multipart(limit = "64MB")]
    #[schema(value_type = Vec<String>)]
    pub nzb_files: Vec<Bytes>,
    #[schema(value_type = Option<i32>)]
    pub category_id: Option<Text<i32>>,
}

#[derive(Debug, Default, Deserialize)]
pub struct HistoryQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NzbIntegrationHealthResponse {
    pub integration_id: i64,
    pub status: String,
    pub http_status: Option<u16>,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PushNzbRequest {
    pub integration_id: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PushNzbResponse {
    pub integration_id: i64,
    pub upstream_response: String,
}

pub fn config(cfg: &mut ServiceConfig) {
    cfg.service(
        resource("")
            .route(get().to(search_nzb))
            .route(post().to(upload_nzb)),
    );
    cfg.service(resource("/import").route(post().to(batch_import_nzb)));
    cfg.service(resource("/import/{job_id}").route(get().to(get_import_job)));
    cfg.service(resource("/history/uploads").route(get().to(upload_history)));
    cfg.service(resource("/history/downloads").route(get().to(download_history)));
    cfg.service(resource("/stats").route(get().to(stats)));
    cfg.service(
        resource("/anime/quality")
            .route(get().to(quality::quality))
            .route(post().to(quality::review)),
    );
    cfg.service(resource("/integration-events").route(get().to(integration_events)));
    cfg.service(resource("/push-targets").route(get().to(list_push_targets)));
    cfg.service(
        resource("/anime/watchlist")
            .route(get().to(list_watchlist))
            .route(post().to(upsert_watchlist)),
    );
    cfg.service(resource("/anime/watchlist/{id}").route(delete().to(delete_watchlist)));
    cfg.service(resource("/anime/mal/top").route(get().to(mal::get_mal_top)));
    cfg.service(resource("/anime/mal/import").route(post().to(mal::import_mal_anime)));
    cfg.service(resource("/anime/mal/sync-collage").route(post().to(mal::sync_mal_collage)));
    cfg.service(resource("/anime/resolve").route(post().to(mal::resolve_anime)));
    cfg.service(
        resource("/anime/metadata/{title_group_id}").route(get().to(mal::get_title_anime_metadata)),
    );
    cfg.service(resource("/anime/reconcile").route(post().to(mal::reconcile_anime_catalog)));
    cfg.service(
        resource("/title-groups/{title_group_id}/completeness")
            .route(get().to(completeness::get_title_group_completeness)),
    );
    cfg.service(resource("/anime/spotlights").route(put().to(set_spotlights)));
    cfg.service(
        resource("/anime/preference")
            .route(get().to(preference))
            .route(put().to(save_preference)),
    );
    cfg.service(
        resource("/staff-emoji")
            .route(put().to(discovery::move_emoji))
            .route(get().to(discovery::emoji_usage)),
    );
    cfg.service(resource("/staff-page").route(get().to(discovery::staff_page)));
    cfg.service(resource("/anime/cards").route(get().to(anime_read)));
    cfg.service(resource("/catalog-gaps").route(get().to(completeness::get_catalog_gaps)));
    cfg.service(
        resource("/integrations")
            .route(get().to(list_integrations))
            .route(post().to(upsert_integration)),
    );
    cfg.service(resource("/integrations/{id}").route(delete().to(delete_integration)));
    cfg.service(
        resource("/integrations/{id}/health").route(post().to(check_integration_health_handler)),
    );
    cfg.service(
        resource("/{id}")
            .route(get().to(get_detail))
            .route(put().to(update_release))
            .route(delete().to(delete_release)),
    );
    cfg.service(resource("/{id}/download").route(get().to(download_nzb)));
    cfg.service(resource("/{id}/moderation").route(post().to(moderate_release)));
    cfg.service(resource("/{id}/push").route(post().to(push_release_to_integration)));
}

struct UploadNzbOptions {
    user_id: i32,
    upload_method: String,
    override_name: Option<String>,
    category_id: Option<i32>,
    title_group_id: Option<i32>,
    edition_group_id: Option<i32>,
    imdb_id: Option<String>,
    tmdb_id: Option<String>,
    tvdb_id: Option<String>,
    anidb_id: Option<String>,
    anilist_id: Option<String>,
    mal_id: Option<String>,
    nfo_content: Option<String>,
    anonymous: bool,
}

const NZB_UPLOAD_BONUS_POINTS: i64 = 10;
const MAX_NFO_BYTES: usize = 512 * 1024;

fn decode_nfo_bytes(raw: &[u8]) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    let slice = raw.get(..MAX_NFO_BYTES).unwrap_or(raw);
    let text = match std::str::from_utf8(slice) {
        Ok(s) => s.to_owned(),
        Err(_) => slice.iter().map(|&b| char::from(b)).collect(),
    };
    let clean = text.replace('\0', "");
    (!clean.trim().is_empty()).then_some(clean)
}

fn normalize_external_id(raw: Option<String>) -> Option<String> {
    let value = raw?.trim().to_owned();
    if value.is_empty() {
        return None;
    }
    if value.chars().all(|c| c.is_ascii_digit()) {
        return Some(value);
    }
    // Accept hints like `tv/209867`, `movie/550`, or full TMDB/AniList URLs.
    let digits = value
        .split(['/', '-', '?', '#'])
        .find(|seg| !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()))?;
    Some(digits.to_owned())
}

fn spawn_nzb_webhooks(arc: Data<Arcadia>, event: &'static str, summary: &NzbReleaseSummary) {
    let payload = serde_json::json!({
        "event": event,
        "id": summary.id,
        "guid": summary.guid,
        "release_name": summary.release_name,
        "category_id": summary.newznab_category_id,
        "status": summary.status,
        "total_size_bytes": summary.total_size_bytes,
        "tmdb_id": summary.tmdb_id,
        "tvdb_id": summary.tvdb_id,
        "imdb_id": summary.imdb_id,
        "anilist_id": summary.anilist_id,
    });
    tokio::spawn(async move {
        let Ok(hooks) = arc.pool.list_enabled_webhooks().await else {
            return;
        };
        for hook in hooks {
            let started = std::time::Instant::now();
            let res = send_webhook_event(
                &WebhookTarget {
                    integration_id: hook.id,
                    base_url: &hook.base_url,
                    allow_private_lan: hook.allow_private_lan,
                    timeout_seconds: u64::try_from(hook.timeout_seconds).unwrap_or(10),
                    secret_env_key: hook.secret_env_key.as_deref(),
                },
                &payload,
                &arc.integration_breakers,
            )
            .await;
            let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);
            match res {
                Ok(_) => {
                    let _ = arc
                        .pool
                        .record_nzb_integration_event(hook.id, event, true, duration_ms, None)
                        .await;
                }
                Err(err) => {
                    let _ = arc
                        .pool
                        .record_nzb_integration_event(
                            hook.id,
                            event,
                            false,
                            duration_ms,
                            Some(&err),
                        )
                        .await;
                }
            }
        }
    });
}

const MAX_BATCH_IMPORT_FILES: usize = 100;

fn map_nzb_error(err: &arcadia_common::nzb::NzbError) -> Error {
    if matches!(
        err,
        arcadia_common::nzb::NzbError::InputTooLarge { .. }
            | arcadia_common::nzb::NzbError::UncompressedTooLarge { .. }
    ) {
        Error::NzbTooLarge(err.to_string())
    } else {
        Error::NzbInvalid(err.to_string())
    }
}

fn build_new_nzb_release(raw_bytes: &[u8], opts: UploadNzbOptions) -> Result<NewNzbRelease> {
    let limits = NzbLimits::default();
    let (xml_bytes, was_gzip) =
        decompress_nzb_if_gzip(raw_bytes, &limits).map_err(|err| map_nzb_error(&err))?;
    let parsed = parse_nzb_xml(&xml_bytes, was_gzip, &limits).map_err(|err| map_nzb_error(&err))?;
    let nzb_payload_gz =
        compress_nzb_gzip(&xml_bytes).map_err(|e| Error::NzbInvalid(e.to_string()))?;

    let release_name = opts
        .override_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| parsed.release_name.clone())
        .unwrap_or_else(|| "Untitled NZB".to_owned())
        .chars()
        .take(512)
        .collect::<String>();

    let rel = parse_release_name(&release_name);
    let total_size_bytes = i64::try_from(parsed.total_bytes)
        .map_err(|_| Error::NzbTooLarge("byte overflow".into()))?;
    let file_count = i32::try_from(parsed.files.len())
        .map_err(|_| Error::NzbTooLarge("too many files".into()))?;
    let segment_count = i32::try_from(parsed.segment_count)
        .map_err(|_| Error::NzbTooLarge("too many segments".into()))?;

    let earliest_posted_at = parsed
        .earliest_posted_at_unix
        .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0));
    let latest_posted_at = parsed
        .latest_posted_at_unix
        .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0));

    let files = parsed
        .files
        .iter()
        .enumerate()
        .map(|(idx, f)| NewNzbReleaseFile {
            position: i32::try_from(idx).unwrap_or(i32::MAX),
            poster: f.poster.clone(),
            posted_at: DateTime::<Utc>::from_timestamp(f.posted_at_unix, 0)
                .unwrap_or_else(Utc::now),
            subject: f.subject.clone(),
            filename: f.filename.clone(),
            segment_count: i32::try_from(f.segments.len()).unwrap_or(i32::MAX),
            total_size_bytes: i64::try_from(f.total_bytes).unwrap_or(i64::MAX),
            groups: f.groups.clone(),
        })
        .collect();

    let groups = parsed.all_groups();
    let password_present = parsed.password().is_some();
    // Never store cleartext NZB archive password inside public JSON meta dump.
    let mut safe_meta = parsed.meta.clone();
    safe_meta.remove("password");
    let meta = serde_json::to_value(safe_meta).unwrap_or_else(|_| serde_json::json!({}));

    let mut attributes = Vec::new();
    if let Some(ref res) = rel.resolution {
        attributes.push(("resolution".to_owned(), res.clone()));
    }
    if let Some(ref codec) = rel.video_codec {
        attributes.push(("video_codec".to_owned(), codec.clone()));
    }
    if let Some(ref src) = rel.source {
        attributes.push(("source".to_owned(), src.clone()));
    }
    if let Some(ref grp) = rel.release_group {
        attributes.push(("release_group".to_owned(), grp.clone()));
    }

    let status = if rel.ambiguous && opts.category_id == Some(5070) {
        NzbReleaseStatus::Pending
    } else {
        NzbReleaseStatus::Approved
    };

    let mut languages = rel.languages;
    if let Some(ref nfo) = opts.nfo_content
        && nfo_indicates_ptbr_audio(nfo)
        && !languages.iter().any(|l| l == "pt-BR")
    {
        languages.push("pt-BR".to_owned());
    }

    Ok(NewNzbRelease {
        title_group_id: opts.title_group_id,
        edition_group_id: opts.edition_group_id,
        uploaded_by_id: opts.user_id,
        uploaded_as_anonymous: opts.anonymous,
        upload_method: opts.upload_method,
        status,
        newznab_category_id: opts.category_id.unwrap_or(CAT_OTHER),
        release_name,
        clean_title: (!rel.clean_title.is_empty()).then_some(rel.clean_title),
        release_group: rel.release_group,
        poster: parsed.primary_poster,
        primary_group: parsed.primary_group,
        password_present,
        binary_sha256: parsed.digest.binary_sha256,
        semantic_sha256: parsed.digest.semantic_sha256,
        nzb_payload_gz,
        total_size_bytes,
        file_count,
        segment_count,
        earliest_posted_at,
        latest_posted_at,
        year: rel.year.and_then(|v| i16::try_from(v).ok()),
        resolution: rel.resolution,
        video_codec: rel.video_codec,
        bit_depth: rel.bit_depth,
        source: rel.source,
        dynamic_range: rel.dynamic_range,
        audio_codecs: rel.audio_codecs,
        dual_audio: rel.dual_audio,
        multi_audio: rel.multi_audio,
        languages,
        subtitle_languages: rel.subtitle_languages,
        season: rel.season.and_then(|v| i16::try_from(v).ok()),
        episode: rel.episode.and_then(|v| i16::try_from(v).ok()),
        episode_end: rel.episode_end.and_then(|v| i16::try_from(v).ok()),
        absolute_episode: rel.absolute_episode.and_then(|v| i16::try_from(v).ok()),
        special_kind: rel
            .special_kind
            .map(|k| format!("{k:?}").to_ascii_lowercase()),
        is_batch: rel.is_batch,
        revision: rel.revision.map(i16::from),
        proper_or_repack: rel.proper_or_repack,
        parse_ambiguous: rel.ambiguous,
        imdb_id: opts.imdb_id.filter(|s| !s.trim().is_empty()),
        tmdb_id: normalize_external_id(opts.tmdb_id),
        tvdb_id: normalize_external_id(opts.tvdb_id),
        anidb_id: normalize_external_id(opts.anidb_id),
        anilist_id: normalize_external_id(opts.anilist_id),
        mal_id: normalize_external_id(opts.mal_id),
        kitsu_id: None,
        meta,
        nfo_content: opts.nfo_content,
        files,
        groups,
        attributes,
    })
}

async fn enrich_new_release_with_anime_hub(
    arc: &Arcadia,
    rel: &mut NewNzbRelease,
    user_id: i32,
) -> Result<()> {
    let supplied = rel.anidb_id.is_some() || rel.anilist_id.is_some() || rel.mal_id.is_some();
    if rel.newznab_category_id != 5070 && !supplied {
        return Ok(());
    }
    let parsed = parse_release_name(&rel.release_name);
    let season = parsed
        .season
        .and_then(|n| i16::try_from(n).ok())
        .or(rel.season);
    let conflict = || {
        Error::NzbInvalid(
            "Anime identifiers, title or season disagree. Review the selected entry.".to_owned(),
        )
    };
    if season.zip(rel.season).is_some_and(|(a, b)| a != b)
        || parsed
            .episode
            .and_then(|n| i16::try_from(n).ok())
            .zip(rel.episode)
            .is_some_and(|(a, b)| a != b)
    {
        return Err(conflict());
    }
    let local = if let Some(tg) = rel.title_group_id {
        arc.pool.get_title_anime_metadata(tg).await?
    } else {
        None
    };
    let hint = rel
        .anidb_id
        .as_ref()
        .map(|v| format!("anidb:{v}"))
        .or_else(|| rel.anilist_id.as_ref().map(|v| format!("anilist:{v}")))
        .or_else(|| rel.mal_id.as_ref().map(|v| format!("mal:{v}")))
        .unwrap_or_else(|| rel.release_name.clone());
    if !supplied && !arc.anime_hub.has_warm_cache_or_custom_endpoints(arc) && local.is_none() {
        return Ok(());
    }
    let resolved = match crate::services::anime_hub_service::resolve_and_optionally_import_anime(
        arc,
        &hint,
        false,
        Some(user_id),
    )
    .await
    {
        Ok(value) => value,
        Err(e) if supplied => return Err(e),
        Err(_) => {
            rel.parse_ambiguous = true;
            return Ok(());
        }
    };
    let ids = &resolved.ids;
    if !crate::services::anime_hub_service::trustworthy(&resolved.confidence) {
        if supplied || resolved.confidence == "conflict" {
            return Err(conflict());
        }
        rel.parse_ambiguous = true;
        return Ok(());
    }
    if season.zip(ids.tvdb_season).is_some_and(|(a, b)| a != b)
        || (season.is_some_and(|n| n > 1) && ids.tvdb_season.is_none())
        || rel
            .title_group_id
            .zip(resolved.title_group_id)
            .is_some_and(|(a, b)| a != b)
        || [
            (&rel.anidb_id, &ids.anidb_id),
            (&rel.anilist_id, &ids.anilist_id),
            (&rel.mal_id, &ids.mal_id),
            (&rel.tvdb_id, &ids.tvdb_id),
            (&rel.tmdb_id, &ids.tmdb_id),
            (&rel.imdb_id, &ids.imdb_id),
        ]
        .iter()
        .any(|(a, b)| a.is_some() && b.is_some() && a != b)
    {
        return Err(conflict());
    }
    if let Some(meta) = local
        && resolved.title_group_id.is_none()
        && (meta.tvdb_id.is_none() || meta.tvdb_id != ids.tvdb_id)
    {
        return Err(conflict());
    }
    if rel.title_group_id.is_none() {
        rel.title_group_id = resolved.title_group_id;
    }
    rel.clean_title = Some(resolved.canonical_title);
    rel.anidb_id = ids.anidb_id.clone().or(rel.anidb_id.take());
    rel.anilist_id = ids.anilist_id.clone().or(rel.anilist_id.take());
    rel.mal_id = ids.mal_id.clone().or(rel.mal_id.take());
    rel.tvdb_id = ids.tvdb_id.clone().or(rel.tvdb_id.take());
    rel.tmdb_id = ids.tmdb_id.clone().or(rel.tmdb_id.take());
    rel.imdb_id = ids.imdb_id.clone().or(rel.imdb_id.take());
    rel.kitsu_id = ids.kitsu_id.clone().or(rel.kitsu_id.take());
    Ok(())
}

#[utoipa::path(
    post,
    operation_id = "Upload NZB",
    tag = "NZB",
    path = "/api/nzb",
    request_body(content = UploadNzbForm, content_type = "multipart/form-data"),
    security(("http" = ["Bearer"])),
    responses((status = 201, description = "NZB uploaded and indexed", body = NzbReleaseSummary))
)]
pub async fn upload_nzb(
    form: MultipartForm<UploadNzbForm>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::UploadNzb, req.path())
        .await?;

    let raw_bytes = form.nzb_file.data.to_vec();
    let opts = UploadNzbOptions {
        user_id: user.sub,
        upload_method: "manual".to_owned(),
        override_name: form.release_name.as_ref().map(|t| t.0.clone()),
        category_id: form.category_id.as_ref().map(|t| t.0),
        title_group_id: form.title_group_id.as_ref().map(|t| t.0),
        edition_group_id: form.edition_group_id.as_ref().map(|t| t.0),
        imdb_id: form.imdb_id.as_ref().map(|t| t.0.clone()),
        tmdb_id: form.tmdb_id.as_ref().map(|t| t.0.clone()),
        tvdb_id: form.tvdb_id.as_ref().map(|t| t.0.clone()),
        anidb_id: form.anidb_id.as_ref().map(|t| t.0.clone()),
        anilist_id: form.anilist_id.as_ref().map(|t| t.0.clone()),
        mal_id: form.mal_id.as_ref().map(|t| t.0.clone()),
        nfo_content: form
            .nfo_file
            .as_ref()
            .and_then(|f| decode_nfo_bytes(&f.data)),
        anonymous: form.anonymous.as_ref().is_some_and(|t| t.0),
    };
    let mut new_release =
        tokio::task::spawn_blocking(move || build_new_nzb_release(&raw_bytes, opts))
            .await
            .map_err(|e| Error::NzbInvalid(format!("parser task failed: {e}")))?
            .inspect_err(|_| record_nzb_upload("invalid"))?;
    enrich_new_release_with_anime_hub(&arc, &mut new_release, user.sub).await?;

    let created = arc
        .pool
        .create_nzb_release(&new_release)
        .await
        .inspect_err(|err| match err {
            Error::NzbDuplicateBinary(_) => record_nzb_upload("duplicate"),
            _ => record_nzb_upload("error"),
        })?;
    record_nzb_upload("ok");
    if created.status == NzbReleaseStatus::Approved {
        let _ = arc
            .pool
            .award_nzb_upload_reward_once(
                user.sub,
                created.id,
                NZB_UPLOAD_BONUS_POINTS,
                &created.release_name,
            )
            .await;
        spawn_nzb_webhooks(arc.clone(), "nzb.uploaded", &created);
        arc.home_page_cache.latest_uploads.invalidate();
        *arc.completeness.cards.lock().await = None;
    }
    Ok(HttpResponse::Created().json(created))
}

#[utoipa::path(
    post,
    operation_id = "Batch import NZBs",
    tag = "NZB",
    path = "/api/nzb/import",
    request_body(content = BatchImportNzbForm, content_type = "multipart/form-data"),
    security(("http" = ["Bearer"])),
    responses((status = 201, description = "Batch import job finished", body = NzbImportJobRow))
)]
pub async fn batch_import_nzb(
    form: MultipartForm<BatchImportNzbForm>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::UploadNzb, req.path())
        .await?;

    if form.nzb_files.is_empty() || form.nzb_files.len() > MAX_BATCH_IMPORT_FILES {
        return Err(Error::NzbInvalid(format!(
            "batch import accepts between 1 and {MAX_BATCH_IMPORT_FILES} NZB files"
        )));
    }

    let total = i32::try_from(form.nzb_files.len()).unwrap_or(i32::MAX);
    let job = arc.pool.create_nzb_import_job(user.sub, total).await?;
    let cat_id = form.category_id.as_ref().map(|t| t.0);

    let mut succeeded = 0i32;
    let mut duplicates = 0i32;
    let mut failed = 0i32;
    let mut errors = Vec::new();

    for (idx, file) in form.nzb_files.iter().enumerate() {
        let raw_bytes = file.data.to_vec();
        let file_name = file.file_name.clone();
        let opts = UploadNzbOptions {
            user_id: user.sub,
            upload_method: "batch_import".to_owned(),
            override_name: file_name.clone(),
            category_id: cat_id,
            title_group_id: None,
            edition_group_id: None,
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            anilist_id: None,
            mal_id: None,
            nfo_content: None,
            anonymous: false,
        };
        let parsed_res =
            tokio::task::spawn_blocking(move || build_new_nzb_release(&raw_bytes, opts))
                .await
                .map_err(|e| Error::NzbInvalid(format!("parser task failed: {e}")))?;
        match parsed_res {
            Ok(mut release) => {
                if let Err(err) =
                    enrich_new_release_with_anime_hub(&arc, &mut release, user.sub).await
                {
                    failed = failed.saturating_add(1);
                    errors.push(serde_json::json!({"index":idx,"file":file.file_name,"status":"failed","error":err.to_string()}));
                    continue;
                }
                match arc.pool.create_nzb_release(&release).await {
                    Ok(_) => succeeded = succeeded.saturating_add(1),
                    Err(Error::NzbDuplicateBinary(existing_id)) => {
                        duplicates = duplicates.saturating_add(1);
                        errors.push(serde_json::json!({
                            "index": idx,
                            "file": file.file_name,
                            "status": "duplicate",
                            "existing_id": existing_id
                        }));
                    }
                    Err(err) => {
                        failed = failed.saturating_add(1);
                        errors.push(serde_json::json!({
                            "index": idx,
                            "file": file.file_name,
                            "status": "failed",
                            "error": err.to_string()
                        }));
                    }
                }
            }
            Err(err) => {
                failed = failed.saturating_add(1);
                errors.push(serde_json::json!({
                    "index": idx,
                    "file": file.file_name,
                    "status": "invalid",
                    "error": err.to_string()
                }));
            }
        }
    }

    let status = if failed > 0 && succeeded == 0 && duplicates == 0 {
        NzbImportJobStatus::Failed
    } else {
        NzbImportJobStatus::Completed
    };

    let finished = arc
        .pool
        .finish_nzb_import_job(
            job.id,
            status,
            succeeded,
            duplicates,
            failed,
            &serde_json::Value::Array(errors),
        )
        .await?;

    Ok(HttpResponse::Created().json(finished))
}

#[utoipa::path(
    get,
    operation_id = "Get NZB import job",
    tag = "NZB",
    path = "/api/nzb/import/{job_id}",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Import job status", body = NzbImportJobRow))
)]
pub async fn get_import_job(
    path: Path<i64>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let is_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;
    let job = arc
        .pool
        .get_nzb_import_job(path.into_inner(), user.sub, is_mod)
        .await?;
    Ok(HttpResponse::Ok().json(job))
}

#[utoipa::path(
    get,
    operation_id = "Search NZB releases",
    tag = "NZB",
    path = "/api/nzb",
    params(SearchNzbQuery),
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Paginated NZB search results", body = NzbSearchResponse))
)]
pub async fn search_nzb(
    query: Query<SearchNzbQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .check_and_increment_api_key_quota(api_key_id, false)
            .await?
    {
        record_nzb_security_rejection("daily_search_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }
    let is_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;
    let mut search_query = query.into_inner();
    if !is_mod {
        search_query.status = Some(NzbReleaseStatus::Approved);
    }
    let max_limit = i64::from(arc.api.max_page_size.max(1));
    let res = arc
        .pool
        .search_nzb_releases(&search_query, 25, max_limit)
        .await?;
    record_nzb_search("rest");
    Ok(HttpResponse::Ok().json(res))
}

#[utoipa::path(
    get,
    operation_id = "Get NZB release detail",
    tag = "NZB",
    path = "/api/nzb/{id}",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "NZB release details", body = NzbReleaseDetail))
)]
pub async fn get_detail(
    path: Path<i64>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    let is_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;
    let detail = arc.pool.get_nzb_release_detail(id).await?;
    if detail.release.status != NzbReleaseStatus::Approved && !is_mod {
        let owner_id = arc.pool.get_nzb_uploader_id(id).await?;
        if owner_id != Some(user.sub) {
            return Err(Error::NzbNotFound);
        }
    }
    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .check_and_increment_api_key_quota(api_key_id, false)
            .await?
    {
        record_nzb_security_rejection("daily_search_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }
    Ok(HttpResponse::Ok().json(detail))
}

#[utoipa::path(
    get,
    operation_id = "Download NZB file",
    tag = "NZB",
    path = "/api/nzb/{id}/download",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "NZB XML file", content_type = "application/x-nzb"))
)]
pub async fn download_nzb(
    path: Path<i64>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DownloadNzb, req.path())
        .await?;
    let id = path.into_inner();
    let is_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;

    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .has_api_key_quota_remaining(api_key_id, true)
            .await?
    {
        record_nzb_security_rejection("daily_download_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }

    let payload = arc.pool.get_nzb_release_payload(id, !is_mod).await?;
    let (xml_bytes, _) = decompress_nzb_if_gzip(&payload.nzb_payload_gz, &NzbLimits::default())
        .map_err(|e| Error::NzbInvalid(e.to_string()))?;

    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .check_and_increment_api_key_quota(api_key_id, true)
            .await?
    {
        record_nzb_security_rejection("daily_download_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }

    arc.pool
        .record_nzb_download(id, user.sub, user.api_key_id, "web")
        .await?;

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

    record_nzb_download("web");
    Ok(HttpResponse::Ok()
        .insert_header(("Content-Type", "application/x-nzb"))
        .insert_header(cd)
        .body(xml_bytes))
}

#[utoipa::path(
    put,
    operation_id = "Update NZB release metadata",
    tag = "NZB",
    path = "/api/nzb/{id}",
    request_body = UpdateNzbReleaseRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Updated NZB release", body = NzbReleaseSummary))
)]
pub async fn update_release(
    path: Path<i64>,
    body: Json<UpdateNzbReleaseRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;
    let updated = arc
        .pool
        .update_nzb_release_metadata(path.into_inner(), &body)
        .await?;
    arc.home_page_cache.latest_uploads.invalidate();
    *arc.completeness.cards.lock().await = None;
    Ok(HttpResponse::Ok().json(updated))
}

#[utoipa::path(
    post,
    operation_id = "Moderate NZB release",
    tag = "NZB",
    path = "/api/nzb/{id}/moderation",
    request_body = ModerateNzbReleaseRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Moderated NZB release", body = NzbReleaseSummary))
)]
pub async fn moderate_release(
    path: Path<i64>,
    body: Json<ModerateNzbReleaseRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;
    let (updated, previous) = arc
        .pool
        .moderate_nzb_release(
            path.into_inner(),
            user.sub,
            body.status,
            body.reason.as_deref(),
        )
        .await?;
    if previous == NzbReleaseStatus::Pending
        && updated.status == NzbReleaseStatus::Approved
        && let Ok(Some(uploader_id)) = arc.pool.get_nzb_uploader_id(updated.id).await
    {
        let _ = arc
            .pool
            .award_nzb_upload_reward_once(
                uploader_id,
                updated.id,
                NZB_UPLOAD_BONUS_POINTS,
                &updated.release_name,
            )
            .await;
    }
    spawn_nzb_webhooks(arc.clone(), "nzb.moderated", &updated);
    arc.home_page_cache.latest_uploads.invalidate();
    *arc.completeness.cards.lock().await = None;
    Ok(HttpResponse::Ok().json(updated))
}

#[utoipa::path(
    delete,
    operation_id = "Soft delete NZB release",
    tag = "NZB",
    path = "/api/nzb/{id}",
    security(("http" = ["Bearer"])),
    responses((status = 204, description = "NZB release soft-deleted"))
)]
pub async fn delete_release(
    path: Path<i64>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;
    arc.pool
        .soft_delete_nzb_release(path.into_inner(), user.sub, None)
        .await?;
    arc.home_page_cache.latest_uploads.invalidate();
    *arc.completeness.cards.lock().await = None;
    Ok(HttpResponse::NoContent().finish())
}

#[utoipa::path(
    get,
    operation_id = "List NZB upload history",
    tag = "NZB",
    path = "/api/nzb/history/uploads",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "User upload history", body = Vec<NzbReleaseSummary>))
)]
pub async fn upload_history(
    query: Query<HistoryQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let items = arc
        .pool
        .list_nzb_upload_history(
            user.sub,
            query.limit.unwrap_or(25),
            query.offset.unwrap_or(0),
        )
        .await?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    get,
    operation_id = "List NZB download history",
    tag = "NZB",
    path = "/api/nzb/history/downloads",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "User download history", body = Vec<NzbDownloadHistoryRow>))
)]
pub async fn download_history(
    query: Query<HistoryQuery>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let items = arc
        .pool
        .list_nzb_download_history(
            user.sub,
            query.limit.unwrap_or(25),
            query.offset.unwrap_or(0),
        )
        .await?;
    Ok(HttpResponse::Ok().json(items))
}

#[utoipa::path(
    get,
    operation_id = "Get NZB indexer stats",
    tag = "NZB",
    path = "/api/nzb/stats",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Indexer aggregate metrics", body = NzbStatsResponse))
)]
pub async fn stats(arc: Data<Arcadia>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(arc.pool.get_nzb_stats().await?))
}

#[utoipa::path(
    get,
    operation_id = "List NZB integrations",
    tag = "NZB",
    path = "/api/nzb/integrations",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Configured integrations", body = Vec<NzbIntegrationRow>))
)]
pub async fn list_integrations(
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageNzbIntegrations, req.path())
        .await?;
    Ok(HttpResponse::Ok().json(arc.pool.list_nzb_integrations().await?))
}

#[utoipa::path(
    get,
    operation_id = "Recent NZB integration events",
    tag = "NZB",
    path = "/api/nzb/integration-events",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Redacted event history", body = Vec<NzbIntegrationEvent>))
)]
pub async fn integration_events(
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageNzbIntegrations, req.path())
        .await?;
    Ok(HttpResponse::Ok().json(arc.pool.recent_nzb_integration_events().await?))
}

#[utoipa::path(
    get,
    operation_id = "List NZB push targets",
    tag = "NZB",
    path = "/api/nzb/push-targets",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Enabled download client push targets (non-secret)", body = Vec<NzbPushTargetRow>))
)]
pub async fn list_push_targets(
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DownloadNzb, req.path())
        .await?;
    Ok(HttpResponse::Ok().json(arc.pool.list_enabled_push_targets().await?))
}

#[utoipa::path(
    get,
    operation_id = "List anime watchlist",
    tag = "NZB",
    path = "/api/nzb/anime/watchlist",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "User anime watchlist entries", body = Vec<NzbAnimeWatchlistRow>))
)]
pub async fn list_watchlist(arc: Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(arc.pool.list_anime_watchlist(user.sub).await?))
}

#[utoipa::path(
    post,
    operation_id = "Upsert anime watchlist entry",
    tag = "NZB",
    path = "/api/nzb/anime/watchlist",
    request_body = UpsertAnimeWatchlistRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Saved anime watchlist entry", body = NzbAnimeWatchlistRow))
)]
pub async fn upsert_watchlist(
    body: Json<UpsertAnimeWatchlistRequest>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    let saved = arc.pool.upsert_anime_watchlist(user.sub, &body).await?;
    Ok(HttpResponse::Ok().json(saved))
}

#[utoipa::path(
    delete,
    operation_id = "Delete anime watchlist entry",
    tag = "NZB",
    path = "/api/nzb/anime/watchlist/{id}",
    security(("http" = ["Bearer"])),
    responses((status = 204, description = "Anime watchlist entry deleted"))
)]
pub async fn delete_watchlist(
    path: Path<i64>,
    arc: Data<Arcadia>,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .delete_anime_watchlist(path.into_inner(), user.sub)
        .await?;
    Ok(HttpResponse::NoContent().finish())
}

#[utoipa::path(
    post,
    operation_id = "Upsert NZB integration",
    tag = "NZB",
    path = "/api/nzb/integrations",
    request_body = UpsertNzbIntegrationRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Saved integration", body = NzbIntegrationRow))
)]
pub async fn upsert_integration(
    body: Json<UpsertNzbIntegrationRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageNzbIntegrations, req.path())
        .await?;

    let kind = body.kind.trim().to_ascii_lowercase();
    if !is_supported_integration_kind(&kind) {
        return Err(Error::NzbInvalid(format!(
            "unsupported integration kind '{kind}' (allowed: sabnzbd, nzbget, infinidysk, ether, aiostreams, nuvio, webhook)"
        )));
    }
    if let Some(key) = body
        .secret_env_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && !is_valid_secret_env_key(key)
    {
        return Err(Error::NzbInvalid(format!(
            "secret_env_key must start with {INTEGRATION_SECRET_ENV_PREFIX} and contain only A-Z, 0-9, _"
        )));
    }
    validate_outbound_url(&body.base_url, body.allow_private_lan)
        .await
        .map_err(|reason| {
            record_nzb_security_rejection("ssrf");
            Error::SsrfBlocked(reason)
        })?;

    let saved = arc.pool.upsert_nzb_integration(&body, user.sub).await?;
    Ok(HttpResponse::Ok().json(saved))
}

#[utoipa::path(
    delete,
    operation_id = "Delete NZB integration",
    tag = "NZB",
    path = "/api/nzb/integrations/{id}",
    security(("http" = ["Bearer"])),
    responses((status = 204, description = "Integration deleted"))
)]
pub async fn delete_integration(
    path: Path<i64>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageNzbIntegrations, req.path())
        .await?;
    arc.pool.delete_nzb_integration(path.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}

#[utoipa::path(
    post,
    operation_id = "Check NZB integration health",
    tag = "NZB",
    path = "/api/nzb/integrations/{id}/health",
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "Health check result", body = NzbIntegrationHealthResponse))
)]
pub async fn check_integration_health_handler(
    path: Path<i64>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageNzbIntegrations, req.path())
        .await?;

    let id = path.into_inner();
    let cfg = arc.pool.get_nzb_integration(id).await?;
    let target = HealthCheckTarget {
        integration_id: cfg.id,
        kind: &cfg.kind,
        base_url: &cfg.base_url,
        allow_private_lan: cfg.allow_private_lan,
        timeout_seconds: u64::try_from(cfg.timeout_seconds).unwrap_or(15),
        max_retries: u8::try_from(cfg.max_retries).unwrap_or(2),
        secret_env_key: cfg.secret_env_key.as_deref(),
    };
    let result: IntegrationCheckResult =
        check_integration_health(&target, &arc.integration_breakers).await;

    let _ = arc
        .pool
        .record_nzb_integration_health(
            cfg.id,
            &result.status,
            result.error.as_deref(),
            result.http_status.and_then(|c| i16::try_from(c).ok()),
            i32::try_from(result.duration_ms).unwrap_or(i32::MAX),
        )
        .await;

    Ok(HttpResponse::Ok().json(NzbIntegrationHealthResponse {
        integration_id: cfg.id,
        status: result.status,
        http_status: result.http_status,
        duration_ms: result.duration_ms,
        error: result.error,
    }))
}

#[utoipa::path(
    post,
    operation_id = "Push NZB to integration",
    tag = "NZB",
    path = "/api/nzb/{id}/push",
    request_body = PushNzbRequest,
    security(("http" = ["Bearer"])),
    responses((status = 200, description = "NZB forwarded to integration", body = PushNzbResponse))
)]
pub async fn push_release_to_integration(
    path: Path<i64>,
    body: Json<PushNzbRequest>,
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::DownloadNzb, req.path())
        .await?;

    let cfg = arc.pool.get_nzb_integration(body.integration_id).await?;
    if !cfg.enabled || !matches!(cfg.kind.as_str(), "sabnzbd" | "nzbget" | "infinidysk") {
        return Err(Error::NzbInvalid(
            "target integration is disabled or does not accept NZB push".to_owned(),
        ));
    }

    let id = path.into_inner();
    let is_mod = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ModerateNzb)
        .await?;
    let is_int_admin = arc
        .pool
        .user_has_permission(user.sub, &UserPermission::ManageNzbIntegrations)
        .await?;
    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .has_api_key_quota_remaining(api_key_id, true)
            .await?
    {
        record_nzb_security_rejection("daily_download_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }
    let payload = arc.pool.get_nzb_release_payload(id, !is_mod).await?;
    let (xml_bytes, _) = decompress_nzb_if_gzip(&payload.nzb_payload_gz, &NzbLimits::default())
        .map_err(|e| Error::NzbInvalid(e.to_string()))?;
    let filename = sanitize_download_filename(&payload.release_name, "release", "nzb");

    // Reserve quota atomically before outbound push to prevent concurrent bypasses;
    // refund if the push fails so offline clients never burn daily quota.
    if let Some(api_key_id) = user.api_key_id
        && !arc
            .pool
            .check_and_increment_api_key_quota(api_key_id, true)
            .await?
    {
        record_nzb_security_rejection("daily_download_quota");
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }

    let started = std::time::Instant::now();
    let target = PushNzbTarget {
        integration_id: cfg.id,
        base_url: &cfg.base_url,
        allow_private_lan: cfg.allow_private_lan,
        timeout_seconds: u64::try_from(cfg.timeout_seconds).unwrap_or(15),
        secret_env_key: cfg.secret_env_key.as_deref(),
        filename: &filename,
    };
    let push_res = if cfg.kind == "nzbget" {
        push_nzb_to_nzbget(&target, xml_bytes, &arc.integration_breakers).await
    } else {
        push_nzb_to_sabnzbd(&target, xml_bytes, &arc.integration_breakers).await
    };
    let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);
    match push_res {
        Ok(upstream_response) => {
            let _ = arc
                .pool
                .record_nzb_download(id, user.sub, user.api_key_id, &cfg.kind)
                .await;
            let _ = arc
                .pool
                .record_nzb_integration_event(cfg.id, "push", true, duration_ms, None)
                .await;
            Ok(HttpResponse::Ok().json(PushNzbResponse {
                integration_id: cfg.id,
                upstream_response,
            }))
        }
        Err(err) => {
            if let Some(api_key_id) = user.api_key_id {
                let _ = arc.pool.refund_api_key_download_quota(api_key_id).await;
            }
            let _ = arc
                .pool
                .record_nzb_integration_event(cfg.id, "push", false, duration_ms, Some(&err))
                .await;
            tracing::warn!(integration_id = cfg.id, kind = %cfg.kind, error = %err, "NZB push failed");
            let client_msg = if is_int_admin {
                err
            } else {
                "failed to forward NZB to download client".to_owned()
            };
            Err(Error::IntegrationFailed(client_msg))
        }
    }
}

#[derive(Deserialize)]
struct AnimeRead {
    home: Option<bool>,
    airing: Option<chrono::NaiveDate>,
    offset: Option<u32>,
    day: Option<chrono::NaiveDate>,
}

async fn anime_read(
    arc: Data<Arcadia>,
    user: Authdata,
    query: Query<AnimeRead>,
) -> Result<HttpResponse> {
    if let Some(key) = user.api_key_id
        && !arc
            .pool
            .check_and_increment_api_key_quota(key, false)
            .await?
    {
        return Err(Error::RateLimitExceeded {
            retry_after_seconds: 3600,
        });
    }
    if let Some(day) = query.airing {
        let result = tokio::time::timeout(
            std::time::Duration::from_millis(2600),
            crate::services::anime_hub_service::broadcast_day(&arc, day),
        )
        .await
        .ok()
        .flatten();
        return Ok(HttpResponse::Ok().json(result));
    }
    let rows = if let Some(day) = query.day {
        arc.pool.anime_day(day).await?
    } else {
        discovery::cards(
            &arc,
            user.sub,
            query.offset.unwrap_or_default() as usize,
            query.home.unwrap_or_default(),
        )
        .await?
    };
    Ok(HttpResponse::Ok().json(rows))
}

async fn set_spotlights(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
    ids: Json<Vec<i32>>,
) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    arc.pool
        .require_permission(user.sub, &UserPermission::ManageSiteHighlights, req.path())
        .await?;
    let ids = ids.into_inner();
    if ids.len() > 5
        || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len()
        || !arc.pool.set_spotlights(&ids).await?
    {
        return Err(Error::NzbInvalid("Invalid spotlight titles".into()));
    }
    *arc.completeness.cards.lock().await = None;
    Ok(HttpResponse::Ok().json(ids))
}
async fn preference(arc: Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    Ok(HttpResponse::Ok().json(arc.pool.quality_preference(user.sub).await?))
}
#[derive(Deserialize)]
struct QualityChoice {
    preference: String,
}
async fn save_preference(
    arc: Data<Arcadia>,
    user: Authdata,
    choice: Json<QualityChoice>,
) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    let value = choice.preference.trim();
    if value.chars().count() > 128 || value.chars().any(char::is_control) {
        return Err(Error::NzbInvalid("Invalid preference".into()));
    }
    arc.pool.save_quality_preference(user.sub, value).await?;
    Ok(HttpResponse::Ok().json(value))
}
