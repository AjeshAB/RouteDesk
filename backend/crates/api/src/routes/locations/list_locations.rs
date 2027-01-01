//! `GET /api/locations`

use axum::{Json, extract::State};
use domain::{
    locations::{Location, LocationFilter, LocationStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::locations;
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
pub struct ListLocationsQuery {
    /// Part of a name, code, city, address or project name.
    search: Option<String>,
    /// Only locations of this project.
    project_id: Option<Uuid>,
    /// Only locations with this status.
    status: Option<LocationStatus>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists locations, by project and name.
#[utoipa::path(
    get,
    path = "/locations",
    tag = "locations",
    params(ListLocationsQuery),
    responses((status = 200, body = Page<Location>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_locations(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListLocationsQuery>,
) -> ApiResult<Json<Page<Location>>> {
    let filter = LocationFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        project_id: query.project_id,
        status: query.status,
        // The service fills this in for customers.
        visible_to: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        locations::list_locations(&state.ctx, &actor, filter, page).await?,
    ))
}
