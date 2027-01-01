//! `GET /api/links/{id}/checks`

use axum::{Json, extract::State};
use domain::{
    monitoring::LinkCheck,
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::monitoring;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the log.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListLinkChecksQuery {
    /// Only checks in which a ping was lost.
    only_losses: Option<bool>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists the checks of a link with every ping, newest first.
#[utoipa::path(
    get,
    path = "/links/{id}/checks",
    tag = "monitoring",
    params(("id" = Uuid, Path), ListLinkChecksQuery),
    responses((status = 200, body = Page<LinkCheck>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_link_checks(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<ListLinkChecksQuery>,
) -> ApiResult<Json<Page<LinkCheck>>> {
    let only_losses = query.only_losses.unwrap_or(false);
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        monitoring::list_link_checks(&state.ctx, &actor, id, only_losses, page).await?,
    ))
}
