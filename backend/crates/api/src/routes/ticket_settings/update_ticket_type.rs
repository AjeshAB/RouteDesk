//! `PUT /api/ticket-types/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketType, TicketTypeInput};
use services::ticket_settings;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a ticket type or switches it off.
#[utoipa::path(
    put,
    path = "/ticket-types/{id}",
    tag = "ticket_settings",
    params(("id" = Uuid, Path)),
    request_body = TicketTypeInput,
    responses((status = 200, body = TicketType), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_type(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketTypeInput>,
) -> ApiResult<Json<TicketType>> {
    Ok(Json(
        ticket_settings::update_ticket_type(&state.ctx, &actor, id, body).await?,
    ))
}
