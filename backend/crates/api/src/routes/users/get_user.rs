//! `GET /api/users/{id}`

use axum::{Json, extract::State};
use domain::users::User;
use services::users;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns one user.
#[utoipa::path(
    get,
    path = "/users/{id}",
    tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = User), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_user(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<User>> {
    Ok(Json(users::get_user(&state.ctx, &actor, id).await?))
}
