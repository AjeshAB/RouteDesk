//! `POST /api/links/{id}/credentials`

use axum::{Json, extract::State, http::StatusCode};
use domain::links::{Credential, CredentialInput};
use services::link_credentials;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Adds a login to a link.
#[utoipa::path(
    post,
    path = "/links/{id}/credentials",
    tag = "link_credentials",
    params(("id" = Uuid, Path)),
    request_body = CredentialInput,
    responses((status = 201, body = Credential), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_credential(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CredentialInput>,
) -> ApiResult<(StatusCode, Json<Credential>)> {
    let created = link_credentials::create_credential(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
