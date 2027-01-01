//! `POST /api/ticket-views`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketView, TicketViewInput};
use services::ticket_views;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Saves a new view.
#[utoipa::path(
    post,
    path = "/ticket-views",
    tag = "ticket_views",
    request_body = TicketViewInput,
    responses((status = 201, body = TicketView), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_view(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketViewInput>,
) -> ApiResult<(StatusCode, Json<TicketView>)> {
    let view = ticket_views::create_ticket_view(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(view)))
}
