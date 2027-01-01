//! `GET /api/tickets/{id}/timeline`

use axum::{Json, extract::State};
use domain::{
    shared::{Page, PageRequest},
    tickets::TimelineItem,
};
use serde::Deserialize;
use services::tickets;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// Which part of the timeline to load.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TimelineQuery {
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Lines per page, up to 100.
    page_size: Option<u32>,
}

/// Lists what people wrote about a ticket and what changed, newest first.
#[utoipa::path(
    get,
    path = "/tickets/{id}/timeline",
    tag = "tickets",
    params(("id" = Uuid, Path), TimelineQuery),
    responses((status = 200, body = Page<TimelineItem>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_timeline(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<TimelineQuery>,
) -> ApiResult<Json<Page<TimelineItem>>> {
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        tickets::list_ticket_timeline(&state.ctx, &actor, id, page).await?,
    ))
}
