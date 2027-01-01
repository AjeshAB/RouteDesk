//! `PUT /api/tickets/{id}/email-addresses`

use axum::{Json, extract::State};
use domain::tickets::Ticket;
use serde::Deserialize;
use services::ticket_emails;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Everyone who is emailed about a ticket from now on.
#[derive(Deserialize, ToSchema)]
pub struct SetEmailAddressesRequest {
    /// Their addresses.
    addresses: Vec<String>,
}

/// Chooses who is emailed about a ticket.
#[utoipa::path(
    put,
    path = "/tickets/{id}/email-addresses",
    tag = "ticket_emails",
    params(("id" = Uuid, Path)),
    request_body = SetEmailAddressesRequest,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_email_addresses(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<SetEmailAddressesRequest>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        ticket_emails::set_email_addresses(&state.ctx, &actor, id, body.addresses).await?,
    ))
}
