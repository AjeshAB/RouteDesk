//! `POST /api/tickets/{id}/status`

use axum::{Json, extract::State};
use domain::tickets::{StatusChange, Ticket};
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Moves a ticket to another status.
#[utoipa::path(
    post,
    path = "/tickets/{id}/status",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = StatusChange,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn change_ticket_status(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<StatusChange>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::change_ticket_status(&state.ctx, &actor, id, body).await?,
    ))
}
