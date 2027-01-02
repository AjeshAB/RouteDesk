//! `POST /api/users/{id}/reset-two-factor`

use axum::{extract::State, http::StatusCode};
use services::users;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a user's two-step sign-in and logs out their devices.
#[utoipa::path(
    post,
    path = "/users/{id}/reset-two-factor",
    tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn reset_user_two_factor(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    users::reset_user_two_factor(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
