//! `GET /api/alerts`

use axum::{Json, extract::State};
use domain::{alerts::Alert, shared::PageRequest};
use serde::{Deserialize, Serialize};
use services::alerts;
use utoipa::{IntoParams, ToSchema};

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Which alerts to list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListAlertsQuery {
    /// Only those that are still true.
    #[serde(default)]
    only_open: bool,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, 100 at most.
    page_size: Option<u32>,
}

/// A page of alerts, and how many are new.
#[derive(Serialize, ToSchema)]
pub struct AlertsResponse {
    /// The alerts, newest first.
    items: Vec<Alert>,
    /// How many there are on all pages.
    total: i64,
    /// This page's number, starting at 1.
    page: u32,
    /// Rows per page.
    page_size: u32,
    /// How many are still true and were not seen, on all pages.
    unread: i64,
}

/// Lists the alerts that you were told about.
#[utoipa::path(
    get,
    path = "/alerts",
    tag = "alerts",
    params(ListAlertsQuery),
    responses((status = 200, body = AlertsResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_alerts(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListAlertsQuery>,
) -> ApiResult<Json<AlertsResponse>> {
    let page = PageRequest::new(query.page, query.page_size);
    let list = alerts::list_alerts(&state.ctx, &actor, query.only_open, page).await?;
    Ok(Json(AlertsResponse {
        items: list.page.items,
        total: list.page.total,
        page: list.page.page,
        page_size: list.page.page_size,
        unread: list.unread,
    }))
}
