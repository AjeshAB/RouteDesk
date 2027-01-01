//! `POST /api/credentials/{id}/reveal`

use axum::{Json, extract::State};
use serde::Serialize;
use services::link_credentials;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// A stored password.
#[derive(Serialize, ToSchema)]
pub struct RevealedPasswordResponse {
    /// The password, as it was typed.
    password: String,
}

/// Shows the password of a login and records who looked.
///
/// A `POST`, because it changes something: it adds a line to the history.
#[utoipa::path(
    post,
    path = "/credentials/{id}/reveal",
    tag = "link_credentials",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = RevealedPasswordResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn reveal_password(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<RevealedPasswordResponse>> {
    let password = link_credentials::reveal_password(&state.ctx, &actor, id).await?;
    Ok(Json(RevealedPasswordResponse { password }))
}
