//! `PUT /api/tickets/{id}/assignees`

use axum::{Json, extract::State};
use domain::tickets::Ticket;
use serde::Deserialize;
use services::tickets;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Everyone who works on a ticket from now on.
#[derive(Deserialize, ToSchema)]
pub struct AssignTicketRequest {
    /// Their user ids. Empty for nobody.
    user_ids: Vec<Uuid>,
}

/// Chooses who works on a ticket.
#[utoipa::path(
    put,
    path = "/tickets/{id}/assignees",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = AssignTicketRequest,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn assign_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<AssignTicketRequest>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::assign_ticket(&state.ctx, &actor, id, body.user_ids).await?,
    ))
}
