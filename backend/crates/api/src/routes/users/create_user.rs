//! `POST /api/users`

use axum::{Json, extract::State, http::StatusCode};
use domain::users::User;
use serde::Serialize;
use services::users;
use utoipa::ToSchema;

use super::user_request::UserRequest;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// A new user.
#[derive(Serialize, ToSchema)]
pub struct CreatedUserResponse {
    /// The user.
    user: User,
    /// Password for the first login.
    temporary_password: String,
}

/// Adds a user and returns their temporary password, which is shown only once.
#[utoipa::path(
    post,
    path = "/users",
    tag = "users",
    request_body = UserRequest,
    responses((status = 201, body = CreatedUserResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_user(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<UserRequest>,
) -> ApiResult<(StatusCode, Json<CreatedUserResponse>)> {
    let created = users::create_user(&state.ctx, &actor, &body.try_into()?).await?;
    Ok((
        StatusCode::CREATED,
        Json(CreatedUserResponse {
            user: created.user,
            temporary_password: created.temporary_password,
        }),
    ))
}
