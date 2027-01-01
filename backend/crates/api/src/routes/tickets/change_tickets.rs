//! `POST /api/tickets/changes`

use axum::{Json, extract::State};
use domain::tickets::{TicketsChange, TicketsChanged};
use services::tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Changes several tickets in the same way.
///
/// Those that cannot change are named in the answer, and the others change all
/// the same.
#[utoipa::path(
    post,
    path = "/tickets/changes",
    tag = "tickets",
    request_body = TicketsChange,
    responses((status = 200, body = TicketsChanged), (status = "4XX", body = ErrorBody)),
)]
pub async fn change_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketsChange>,
) -> ApiResult<Json<TicketsChanged>> {
    Ok(Json(
        tickets::change_tickets(&state.ctx, &actor, body).await?,
    ))
}
