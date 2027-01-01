//! `POST /api/projects`

use axum::{Json, extract::State, http::StatusCode};
use domain::projects::{Project, ProjectInput};
use services::projects;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a project.
#[utoipa::path(
    post,
    path = "/projects",
    tag = "projects",
    request_body = ProjectInput,
    responses((status = 201, body = Project), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_project(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<ProjectInput>,
) -> ApiResult<(StatusCode, Json<Project>)> {
    let created = projects::create_project(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
