//! `PUT /api/ticket-statuses/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketStatus, TicketStatusInput};
use services::ticket_settings;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a status or switches it off.
#[utoipa::path(
    put,
    path = "/ticket-statuses/{id}",
    tag = "ticket_settings",
    params(("id" = Uuid, Path)),
    request_body = TicketStatusInput,
    responses((status = 200, body = TicketStatus), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_status(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketStatusInput>,
) -> ApiResult<Json<TicketStatus>> {
    Ok(Json(
        ticket_settings::update_ticket_status(&state.ctx, &actor, id, body).await?,
    ))
}
