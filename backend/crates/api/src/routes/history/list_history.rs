//! `GET /api/history`

use axum::{Json, extract::State};
use domain::{
    change_log::{EntityType, HistoryEntry},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::history;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Names the record.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListHistoryQuery {
    /// Kind of record.
    entity_type: EntityType,
    /// Its id.
    entity_id: Uuid,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists who changed a record, newest first.
#[utoipa::path(
    get,
    path = "/history",
    tag = "history",
    params(ListHistoryQuery),
    responses((status = 200, body = Page<HistoryEntry>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_history(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListHistoryQuery>,
) -> ApiResult<Json<Page<HistoryEntry>>> {
    let page = PageRequest::new(query.page, query.page_size);
    let entries =
        history::list_history(&state.ctx, &actor, query.entity_type, query.entity_id, page).await?;
    Ok(Json(entries))
}
