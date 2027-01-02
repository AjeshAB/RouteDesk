//! `POST /api/tickets/{id}/boost`

use axum::{Json, extract::State};
use domain::tickets::Ticket;
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Gives a ticket the most urgent priority that is in use.
#[utoipa::path(
    post,
    path = "/tickets/{id}/boost",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn boost_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(tickets::boost_ticket(&state.ctx, &actor, id).await?))
}
