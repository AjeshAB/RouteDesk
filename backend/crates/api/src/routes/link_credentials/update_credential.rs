//! `PUT /api/credentials/{id}`

use axum::{Json, extract::State};
use domain::links::{Credential, CredentialInput};
use services::link_credentials;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a login.
#[utoipa::path(
    put,
    path = "/credentials/{id}",
    tag = "link_credentials",
    params(("id" = Uuid, Path)),
    request_body = CredentialInput,
    responses((status = 200, body = Credential), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_credential(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CredentialInput>,
) -> ApiResult<Json<Credential>> {
    Ok(Json(
        link_credentials::update_credential(&state.ctx, &actor, id, body).await?,
    ))
}
