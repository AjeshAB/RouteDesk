//! `PUT /api/users/{id}`

use axum::{Json, extract::State};
use domain::users::User;
use services::users;
use uuid::Uuid;

use super::user_request::UserRequest;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a user's details, roles, teams or active status.
#[utoipa::path(
    put,
    path = "/users/{id}",
    tag = "users",
    params(("id" = Uuid, Path)),
    request_body = UserRequest,
    responses((status = 200, body = User), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_user(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<UserRequest>,
) -> ApiResult<Json<User>> {
    let input = body.try_into()?;
    Ok(Json(
        users::update_user(&state.ctx, &actor, id, &input).await?,
    ))
}
