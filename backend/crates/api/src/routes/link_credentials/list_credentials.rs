//! `GET /api/links/{id}/credentials`

use axum::{Json, extract::State};
use domain::links::Credential;
use services::link_credentials;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists the logins of a link, without passwords.
#[utoipa::path(
    get,
    path = "/links/{id}/credentials",
    tag = "link_credentials",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<Credential>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_credentials(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<Credential>>> {
    Ok(Json(
        link_credentials::list_credentials(&state.ctx, &actor, id).await?,
    ))
}
