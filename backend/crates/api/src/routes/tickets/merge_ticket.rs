//! `POST /api/tickets/{id}/merge`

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

/// Where a repeated ticket goes.
#[derive(Deserialize, ToSchema)]
pub struct MergeTicketRequest {
    /// The ticket that goes on.
    into_id: Uuid,
}

/// Merges a ticket into another one, which is returned.
#[utoipa::path(
    post,
    path = "/tickets/{id}/merge",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = MergeTicketRequest,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn merge_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<MergeTicketRequest>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::merge_ticket(&state.ctx, &actor, id, body.into_id).await?,
    ))
}
