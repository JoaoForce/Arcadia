use crate::{
    Arcadia,
    middlewares::auth_middleware::Authdata,
    services::anime_hub_service::{resolve_and_optionally_import_anime, trustworthy},
};
use actix_web::{
    HttpRequest, HttpResponse,
    web::{Data, Json},
};
use arcadia_common::{
    error::{Error, Result},
    nzb::parse_release_name,
};
use arcadia_storage::models::{nzb::NzbReconcileCandidateRow, user::UserPermission};
use serde::Deserialize;
use serde_json::{Value, json};
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct Review {
    pub id: i64,
    pub hint: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub undo: Option<i64>,
}

fn issue_fields(r: &NzbReconcileCandidateRow) -> Vec<&'static str> {
    let p = parse_release_name(&r.release_name);
    let mut issues = Vec::new();
    if p.episode
        .and_then(|n| i16::try_from(n).ok())
        .is_some_and(|n| Some(n) != r.episode)
    {
        issues.push("episode");
    }
    if p.season
        .and_then(|n| i16::try_from(n).ok())
        .is_some_and(|n| Some(n) != r.season)
    {
        issues.push("season");
    }
    if r.anidb_id.is_none() || r.mal_id.is_none() || r.anilist_id.is_none() {
        issues.push("missing");
    }
    if r.title_group_id.is_none() {
        issues.push("unlinked");
    }
    issues
}

#[utoipa::path(get,path="/api/nzb/anime/quality",tag="NZB",responses((status=200,description="Anime metadata review queue and recent repairs")))]
pub async fn quality(arc: Data<Arcadia>, req: HttpRequest, user: Authdata) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;
    let releases = arc.pool.list_anime_releases_for_reconcile().await?;
    let mut items = Vec::new();
    let mut cache = std::collections::HashMap::new();
    for r in releases {
        let mut issues = issue_fields(&r);
        if let Some(tg) = r.title_group_id {
            if let std::collections::hash_map::Entry::Vacant(e) = cache.entry(tg) {
                e.insert(arc.pool.get_title_anime_metadata(tg).await?);
            }
            if let Some(Some(meta)) = cache.get(&tg) {
                let pairs = [
                    (&r.anidb_id, &meta.anidb_id),
                    (&r.anilist_id, &meta.anilist_id),
                    (&r.mal_id, &meta.mal_id),
                ];
                if pairs
                    .iter()
                    .any(|(a, b)| a.is_some() && b.is_some() && a != b)
                {
                    if pairs.iter().any(|(a, b)| a.is_some() && a == b) {
                        issues.push("mixed");
                    } else {
                        issues.push("entry");
                    }
                }
            } else {
                issues.push("metadata");
            }
        }
        items.push(json!({"id":r.id,"name":r.release_name,"issues":issues,"group":r.title_group_id,"season":r.season,"episode":r.episode,
    "anidb":r.anidb_id,"anilist":r.anilist_id,"mal":r.mal_id}));
    }
    Ok(HttpResponse::Ok()
        .json(json!({"items":items,"history":arc.pool.anime_review_history().await?})))
}
#[utoipa::path(post,path="/api/nzb/anime/quality",tag="NZB",request_body=Review,responses((status=200,description="Preview, apply a reviewed change or revert last correction")))]
pub async fn review(
    arc: Data<Arcadia>,
    req: HttpRequest,
    user: Authdata,
    body: Json<Review>,
) -> Result<HttpResponse> {
    arc.pool
        .require_permission(user.sub, &UserPermission::ModerateNzb, req.path())
        .await?;
    let id = body.id;
    if let Some(undo) = body.undo {
        let h = arc
            .pool
            .anime_review_history()
            .await?
            .into_iter()
            .find(|h| {
                h.get("id").and_then(Value::as_i64) == Some(undo)
                    && h.get("release_id").and_then(Value::as_i64) == Some(id)
            })
            .ok_or(Error::NzbNotFound)?;
        let change = arc
            .pool
            .save_anime_review(
                id,
                user.sub,
                h.get("proposed").ok_or(Error::NzbNotFound)?,
                h.get("previous").ok_or(Error::NzbNotFound)?,
                Some(undo),
            )
            .await?;
        return Ok(HttpResponse::Ok().json(json!({"change":change})));
    }
    let before = arc.pool.anime_review_state(id).await?;
    let r = arc
        .pool
        .list_anime_releases_for_reconcile()
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or(Error::NzbNotFound)?;
    let file = parse_release_name(&r.release_name);
    let season = file.season.and_then(|s| i16::try_from(s).ok()).or(r.season);
    let hint = body
        .hint
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&r.release_name);
    let result = resolve_and_optionally_import_anime(&arc, hint, false, None).await?;
    let mut after = before.clone();
    let mut status = result.confidence.as_str();
    let ids = &result.ids;
    if season.zip(ids.tvdb_season).is_some_and(|(a, b)| a != b)
        || (season.is_some_and(|n| n > 1) && ids.tvdb_season.is_none())
        || r.title_group_id
            .zip(result.title_group_id)
            .is_some_and(|(a, b)| a != b)
    {
        status = "conflict";
    }
    if trustworthy(status) {
        if r.title_group_id.is_none() {
            *after.get_mut("title_group_id").ok_or(Error::NzbNotFound)? =
                json!(result.title_group_id);
        }
        for (key, val) in [
            ("anidb_id", &ids.anidb_id),
            ("anilist_id", &ids.anilist_id),
            ("mal_id", &ids.mal_id),
            ("tmdb_id", &ids.tmdb_id),
            ("tvdb_id", &ids.tvdb_id),
            ("imdb_id", &ids.imdb_id),
        ] {
            if val.is_some() {
                *after.get_mut(key).ok_or(Error::NzbNotFound)? = json!(val);
            } else if !before.get(key).is_none_or(serde_json::Value::is_null)
                && matches!(key, "anidb_id" | "anilist_id" | "mal_id")
            {
                status = "conflict";
            }
        }
        *after.get_mut("season").ok_or(Error::NzbNotFound)? = json!(season);
    }
    if !trustworthy(status) {
        after = before.clone();
    }
    // A literal SxxEyy number can be reviewed independently of a disputed title.
    if let Some(ep) = file.episode.and_then(|n| i16::try_from(n).ok())
        && file.season.is_some()
        && season == r.season
        && !r.release_name.is_empty()
    {
        *after.get_mut("episode").ok_or(Error::NzbNotFound)? = json!(ep);
    }
    if body.before.is_some() || body.after.is_some() {
        if body.before.as_ref() != Some(&before)
            || body.after.as_ref() != Some(&after)
            || after == before
        {
            return Err(Error::NzbInvalid(
                "Preview changed. Refresh before applying.".to_owned(),
            ));
        }
        let change = arc
            .pool
            .save_anime_review(id, user.sub, &before, &after, None)
            .await?;
        return Ok(HttpResponse::Ok().json(json!({"change":change})));
    }
    Ok(HttpResponse::Ok().json(json!({"before":before,"after":after,"confidence":status,"title":result.canonical_title,"options":result.candidate_anidb_ids,"provider_season":ids.tvdb_season})))
}
