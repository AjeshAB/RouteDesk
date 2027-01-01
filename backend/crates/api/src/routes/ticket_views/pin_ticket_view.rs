//! `PUT /api/ticket-views/{id}/pin`

use axum::{extract::State, http::StatusCode};
use serde::Deserialize;
use services::ticket_views;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Whether a view is in one's own sidebar.
#[derive(Deserialize, ToSchema)]
pub struct PinTicketViewRequest {
    /// Whether it is.
    is_pinned: bool,
}

/// Puts a view in one's own sidebar or takes it out.
#[utoipa::path(
    put,
    path = "/ticket-views/{id}/pin",
    tag = "ticket_views",
    params(("id" = Uuid, Path)),
    request_body = PinTicketViewRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn pin_ticket_view(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<PinTicketViewRequest>,
) -> ApiResult<StatusCode> {
    ticket_views::pin_ticket_view(&state.ctx, &actor, id, body.is_pinned).await?;
    Ok(StatusCode::NO_CONTENT)
}
