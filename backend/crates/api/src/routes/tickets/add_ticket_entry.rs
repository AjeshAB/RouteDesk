//! `POST /api/tickets/{id}/entries`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketEntry, TicketEntryInput};
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Adds a note, call or visit to the timeline.
#[utoipa::path(
    post,
    path = "/tickets/{id}/entries",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = TicketEntryInput,
    responses((status = 201, body = TicketEntry), (status = "4XX", body = ErrorBody)),
)]
pub async fn add_ticket_entry(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketEntryInput>,
) -> ApiResult<(StatusCode, Json<TicketEntry>)> {
    let created = tickets::add_ticket_entry(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
