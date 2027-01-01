//! `GET /api/projects`

use axum::{Json, extract::State};
use domain::{
    projects::{Project, ProjectFilter, ProjectStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::projects;
use utoipa::IntoParams;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListProjectsQuery {
    /// Part of a name or code.
    search: Option<String>,
    /// Only projects with this status.
    status: Option<ProjectStatus>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists projects, by name.
#[utoipa::path(
    get,
    path = "/projects",
    tag = "projects",
    params(ListProjectsQuery),
    responses((status = 200, body = Page<Project>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_projects(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListProjectsQuery>,
) -> ApiResult<Json<Page<Project>>> {
    let filter = ProjectFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        status: query.status,
        // The service fills this in for customers.
        visible_to: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        projects::list_projects(&state.ctx, &actor, filter, page).await?,
    ))
}
