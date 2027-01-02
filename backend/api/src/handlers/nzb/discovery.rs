use super::{
    Arcadia, Authdata, Data, Deserialize, Error, HttpRequest, HttpResponse, Query, Result,
    UserPermission,
};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
pub(super) struct Page {
    kind: String,
    q: Option<String>,
    sort: Option<String>,
    desc: Option<bool>,
    offset: Option<u32>,
}
pub(super) async fn staff_page(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
    query: Query<Page>,
) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    let secret = match query.kind.as_str() {
        "emojis" => {
            arc.pool
                .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
                .await?;
            false
        }
        "categories" | "badges" => {
            let mut allowed = false;
            for permission in [
                UserPermission::CreateUserBadge,
                UserPermission::EditUserBadge,
                UserPermission::DeleteUserBadge,
                UserPermission::CreateUserBadgeCategory,
                UserPermission::EditUserBadgeCategory,
                UserPermission::DeleteUserBadgeCategory,
            ] {
                if arc.pool.user_has_permission(user.sub, &permission).await? {
                    allowed = true;
                    break;
                }
            }
            if !allowed {
                return Ok(HttpResponse::Forbidden().finish());
            }
            arc.pool
                .user_has_permission(user.sub, &UserPermission::ViewInvisibleUserBadges)
                .await?
        }
        _ => return Err(Error::NzbInvalid("Invalid staff table".into())),
    };
    let q = query.q.as_deref().unwrap_or("").trim();
    let sort = query.sort.as_deref().unwrap_or("sort_order");
    if q.chars().count() > 128
        || !matches!(
            sort,
            "name"
                | "sort_order"
                | "description"
                | "category"
                | "badge_type"
                | "is_secret"
                | "enabled"
                | "uses"
                | "created_at"
        )
    {
        return Err(Error::NzbInvalid("Invalid table filter".into()));
    }
    Ok(HttpResponse::Ok().json(
        arc.pool
            .staff_page(
                &query.kind,
                q,
                sort,
                query.desc.unwrap_or(false),
                i64::from(query.offset.unwrap_or_default()),
                secret,
            )
            .await?,
    ))
}

// Cache public catalog fields only. Watchlists and recommendation scores are request-local.
pub(super) struct Catalog {
    details: Arc<tokio::sync::RwLock<HashMap<String, Value>>>,
    built: Instant,
    rows: Arc<Vec<Value>>,
}
const MAX: usize = 25000;
pub(super) async fn cards(
    arc: &Arcadia,
    user: i32,
    offset: usize,
    home: bool,
) -> Result<Vec<Value>> {
    let (rows, details) = {
        let mut cache = arc.completeness.cards.lock().await;
        if let Some(current) = cache
            .as_ref()
            .filter(|c| c.built.elapsed() < Duration::from_secs(30))
        {
            (current.rows.clone(), current.details.clone())
        } else {
            let rows = Arc::new(arc.pool.home_candidates(MAX as i64 + 1).await?);
            let details = Arc::new(tokio::sync::RwLock::new(HashMap::new()));
            *cache = Some(Catalog {
                built: Instant::now(),
                details: details.clone(),
                rows: rows.clone(),
            });
            (rows, details)
        }
    };
    if !home {
        if rows.len() > MAX && offset.saturating_add(500) > MAX {
            return arc.pool.anime_cards(offset as i64, 500).await;
        }
        return hydrate(
            arc,
            &details,
            rows.iter().skip(offset).take(500).cloned().collect(),
        )
        .await;
    }
    let watch = arc.pool.discovery_watchlist(user).await?;
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let mut no_id = HashSet::new();
    for (id, name) in watch {
        let name = name.trim().to_lowercase();
        if let Some(id) = id {
            ids.insert(id);
        } else {
            no_id.insert(name.clone());
        }
        names.insert(name);
    }
    let mut weights = HashMap::<&str, usize>::new();
    let mut formats = HashSet::new();
    let mut result = Vec::new();
    let mut candidates = Vec::new();
    for (i, c) in rows.iter().enumerate() {
        let title = c["title"].as_str().unwrap_or("").trim().to_lowercase();
        let followed = match c["anilistId"].as_str() {
            Some(id) => ids.contains(id) || no_id.contains(&title),
            None => names.contains(&title),
        };
        if followed {
            for tag in tags(c) {
                *weights.entry(tag).or_default() += 1;
            }
            formats.insert((c["formatLabel"].as_str(), c["hasPack"].as_bool()));
        }
        if followed || i < 48 {
            result.push(c.clone())
        } else if c["nzbCount"].as_u64().unwrap_or_default() > 0 {
            candidates.push(c)
        }
    }
    let mut ranked: Vec<_> = candidates
        .into_iter()
        .map(|c| {
            let same = formats.contains(&(c["formatLabel"].as_str(), c["hasPack"].as_bool()));
            let score = tags(c)
                .map(|tag| weights.get(tag).copied().unwrap_or_default())
                .sum::<usize>()
                * 4
                + usize::from(same);
            (score, c["popularity"].as_u64().unwrap_or_default(), c)
        })
        .filter(|x| x.0 > 0)
        .collect();
    ranked.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));
    result.extend(ranked.into_iter().take(24).map(|x| x.2.clone()));
    hydrate(arc, &details, result).await
}

// This map belongs to one snapshot. Do not hold its lock over database I/O
// or cache a user's selection, watchlist or ranking.
async fn hydrate(
    arc: &Arcadia,
    cache: &tokio::sync::RwLock<HashMap<String, Value>>,
    result: Vec<Value>,
) -> Result<Vec<Value>> {
    let mut ids = Vec::new();
    let mut orphans = Vec::new();
    {
        let known = cache.read().await;
        for card in &result {
            if let Some(key) = card.get("key").and_then(Value::as_str)
                && !known.contains_key(key)
            {
                if let Some(id) = card.get("id").and_then(Value::as_i64) {
                    ids.push(id as i32);
                } else {
                    orphans.push(key.to_owned());
                }
            }
        }
    }
    if !ids.is_empty() || !orphans.is_empty() {
        let rows = arc
            .pool
            .card_details(
                0,
                (ids.len() + orphans.len()) as i64,
                Some(&ids),
                Some(&orphans),
            )
            .await?;
        let mut known = cache.write().await;
        for row in rows {
            if let Some(key) = row.get("key").and_then(Value::as_str) {
                known.entry(key.to_owned()).or_insert(row);
            }
        }
    }
    let known = cache.read().await;
    Ok(result
        .iter()
        .filter_map(|c| known.get(c.get("key")?.as_str()?).cloned())
        .collect())
}
fn tags(c: &Value) -> impl Iterator<Item = &str> {
    c["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|tag| !matches!(*tag, "anime" | "tv"))
}

#[derive(Deserialize)]
pub(super) struct EmojiMove {
    id: i32,
    step: i32,
}
#[derive(Deserialize)]
pub(super) struct EmojiId {
    id: i32,
}

async fn require_emoji_editor(arc: &Arcadia, user: &Authdata, req: &HttpRequest) -> Result<()> {
    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;
    Ok(())
}

pub(super) async fn move_emoji(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
    body: super::Json<EmojiMove>,
) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    require_emoji_editor(&arc, &user, &req).await?;
    if !matches!(body.step, -1 | 1) {
        return Err(Error::NzbInvalid("Invalid step".into()));
    }
    arc.pool.move_staff_emoji(body.id, body.step).await?;
    Ok(HttpResponse::NoContent().finish())
}
pub(super) async fn emoji_usage(
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
    query: Query<EmojiId>,
) -> Result<HttpResponse> {
    if user.api_key_id.is_some() {
        return Ok(HttpResponse::Forbidden().finish());
    }
    require_emoji_editor(&arc, &user, &req).await?;
    Ok(HttpResponse::Ok().json(arc.pool.staff_emoji_usage(query.id).await?))
}
