//! `POST /api/users/{id}/reset-password`

use axum::{Json, extract::State};
use serde::Serialize;
use services::users;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// A password to pass on to the user.
#[derive(Serialize, ToSchema)]
pub struct TemporaryPasswordResponse {
    /// Password for the next login. Shown only once.
    temporary_password: String,
}

/// Gives a user a new temporary password and logs out their devices.
#[utoipa::path(
    post,
    path = "/users/{id}/reset-password",
    tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TemporaryPasswordResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn reset_user_password(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<TemporaryPasswordResponse>> {
    let temporary_password = users::reset_user_password(&state.ctx, &actor, id).await?;
    Ok(Json(TemporaryPasswordResponse { temporary_password }))
}
