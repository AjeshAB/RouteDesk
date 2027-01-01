//! `PUT /api/ticket-entry-types/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketEntryType, TicketEntryTypeInput};
use services::ticket_settings;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a kind of entry or switches it off.
#[utoipa::path(
    put,
    path = "/ticket-entry-types/{id}",
    tag = "ticket_settings",
    params(("id" = Uuid, Path)),
    request_body = TicketEntryTypeInput,
    responses((status = 200, body = TicketEntryType), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_entry_type(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketEntryTypeInput>,
) -> ApiResult<Json<TicketEntryType>> {
    Ok(Json(
        ticket_settings::update_ticket_entry_type(&state.ctx, &actor, id, body).await?,
    ))
}
