//! `PUT /api/ticket-entries/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketEntry, TicketEntryInput};
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Corrects one's own entry in a timeline.
#[utoipa::path(
    put,
    path = "/ticket-entries/{id}",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = TicketEntryInput,
    responses((status = 200, body = TicketEntry), (status = "4XX", body = ErrorBody)),
)]
pub async fn correct_ticket_entry(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketEntryInput>,
) -> ApiResult<Json<TicketEntry>> {
    Ok(Json(
        tickets::correct_ticket_entry(&state.ctx, &actor, id, body).await?,
    ))
}
