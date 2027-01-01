//! `GET /api/ticket-tags`

use axum::{Json, extract::State};
use services::tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every tag that a ticket has.
#[utoipa::path(
    get,
    path = "/ticket-tags",
    tag = "tickets",
    responses((status = 200, body = Vec<String>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_tags(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<String>>> {
    Ok(Json(tickets::list_ticket_tags(&state.ctx, &actor).await?))
}
