//! `PUT /api/projects/{id}`

use axum::{Json, extract::State};
use domain::projects::{Project, ProjectInput};
use services::projects;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a project.
#[utoipa::path(
    put,
    path = "/projects/{id}",
    tag = "projects",
    params(("id" = Uuid, Path)),
    request_body = ProjectInput,
    responses((status = 200, body = Project), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_project(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<ProjectInput>,
) -> ApiResult<Json<Project>> {
    Ok(Json(
        projects::update_project(&state.ctx, &actor, id, body).await?,
    ))
}
