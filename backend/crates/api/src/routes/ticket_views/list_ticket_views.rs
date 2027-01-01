//! `GET /api/ticket-views`

use axum::{Json, extract::State};
use domain::tickets::TicketView;
use services::ticket_views;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists the shared views and one's own.
#[utoipa::path(
    get,
    path = "/ticket-views",
    tag = "ticket_views",
    responses((status = 200, body = Vec<TicketView>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_views(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TicketView>>> {
    Ok(Json(
        ticket_views::list_ticket_views(&state.ctx, &actor).await?,
    ))
}
