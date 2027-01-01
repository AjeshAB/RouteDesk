//! `GET /api/links`

use axum::{Json, extract::State};
use domain::{
    links::{Link, LinkFilter, Stage},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::links;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListLinksQuery {
    /// Part of a code, circuit, static IP address, location, project or ISP.
    search: Option<String>,
    /// Only links of this project.
    project_id: Option<Uuid>,
    /// Only links at this location.
    location_id: Option<Uuid>,
    /// Only links of this ISP.
    isp_id: Option<Uuid>,
    /// Only links at this stage.
    stage: Option<Stage>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists links, by project, location and role.
#[utoipa::path(
    get,
    path = "/links",
    tag = "links",
    params(ListLinksQuery),
    responses((status = 200, body = Page<Link>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_links(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListLinksQuery>,
) -> ApiResult<Json<Page<Link>>> {
    let filter = LinkFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        project_id: query.project_id,
        location_id: query.location_id,
        isp_id: query.isp_id,
        stage: query.stage,
        // The service fills this in for customers.
        visible_to: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        links::list_links(&state.ctx, &actor, filter, page).await?,
    ))
}
