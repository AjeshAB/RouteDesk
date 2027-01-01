//! `PUT /api/ticket-views/{id}`

use axum::{Json, extract::State};
use domain::tickets::{TicketView, TicketViewInput};
use services::ticket_views;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a saved view.
#[utoipa::path(
    put,
    path = "/ticket-views/{id}",
    tag = "ticket_views",
    params(("id" = Uuid, Path)),
    request_body = TicketViewInput,
    responses((status = 200, body = TicketView), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_view(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketViewInput>,
) -> ApiResult<Json<TicketView>> {
    Ok(Json(
        ticket_views::update_ticket_view(&state.ctx, &actor, id, body).await?,
    ))
}
