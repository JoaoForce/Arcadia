use std::collections::HashMap;

use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json, Query},
};
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::{
    collage::{CollageCategory, EditedCollage, UserCreatedCollage},
    nzb::NzbMalCatalogMatchRow,
    user::UserPermission,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::mal_service::{
        MalAnimeMetadata, MalRankingKind, fetch_mal_anime_by_id, fetch_mal_top_ranking,
        mal_metadata_to_user_title_group, parse_mal_id,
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

async fn ensure_mal_title_group(
    arc: &Arcadia,
    item: &MalAnimeMetadata,
    user_id: i32,
) -> Result<(i32, bool)> {
    if let Some(existing_id) = arc
        .pool
        .does_title_group_with_link_exist(&item.mal_url)
        .await?
    {
        return Ok((existing_id, false));
    }
    if let Some(anilist_id) = item.anilist_id {
        let anilist_url = format!("https://anilist.co/anime/{anilist_id}");
        if let Some(existing_id) = arc
            .pool
            .does_title_group_with_link_exist(&anilist_url)
            .await?
        {
            return Ok((existing_id, false));
        }
    }

    let mut form = mal_metadata_to_user_title_group(item);
    form.tags = arc.pool.resolve_tag_names(&form.tags).await?;
    let created = arc.pool.create_title_group(&form, user_id).await?;
    Ok((created.id, true))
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
    if created {
        arc.home_page_cache.invalidate_title_group_sections();
    }

    Ok(HttpResponse::Ok().json(ImportMalAnimeResponse {
        title_group_id,
        created,
        mal_id: item.mal_id,
        anilist_id: item.anilist_id,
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
