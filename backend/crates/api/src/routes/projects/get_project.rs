//! `GET /api/projects/{id}`

use axum::{Json, extract::State};
use domain::projects::Project;
use services::projects;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns a project.
#[utoipa::path(
    get,
    path = "/projects/{id}",
    tag = "projects",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Project), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_project(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Project>> {
    Ok(Json(projects::get_project(&state.ctx, &actor, id).await?))
}
