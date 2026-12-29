use crate::{Arcadia, middlewares::auth_middleware::Authdata};
use actix_web::{
    HttpResponse,
    web::{Data, Path},
};
use arcadia_common::error::Result;
use arcadia_storage::models::user::CreatedAPIKey;

#[utoipa::path(
    post,
    operation_id = "Rotate API key",
    tag = "User",
    path = "/api/users/api-keys/{id}/rotate",
    params(("id" = i64, Path, description = "ID of the API key to rotate")),
    security(("http" = ["Bearer"])),
    responses(
        (status = 200, description = "Successfully rotated the API key", body = CreatedAPIKey),
    )
)]
pub async fn exec(path: Path<i64>, arc: Data<Arcadia>, user: Authdata) -> Result<HttpResponse> {
    let rotated = arc.pool.rotate_api_key(path.into_inner(), user.sub).await?;
    Ok(HttpResponse::Ok().json(rotated))
}
