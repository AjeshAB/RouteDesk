//! `PUT /api/ticket-priorities/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketPriority, TicketPriorityInput};
use services::ticket_settings;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a priority or switches it off.
#[utoipa::path(
    put,
    path = "/ticket-priorities/{id}",
    tag = "ticket_settings",
    params(("id" = Uuid, Path)),
    request_body = TicketPriorityInput,
    responses((status = 200, body = TicketPriority), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_priority(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketPriorityInput>,
) -> ApiResult<Json<TicketPriority>> {
    Ok(Json(
        ticket_settings::update_ticket_priority(&state.ctx, &actor, id, body).await?,
    ))
}
