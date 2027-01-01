//! `PUT /api/tickets/{id}/tags`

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

/// Every tag of a ticket from now on.
#[derive(Deserialize, ToSchema)]
pub struct SetTicketTagsRequest {
    /// The tags.
    tags: Vec<String>,
}

/// Replaces the tags of a ticket.
#[utoipa::path(
    put,
    path = "/tickets/{id}/tags",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = SetTicketTagsRequest,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_ticket_tags(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<SetTicketTagsRequest>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::set_ticket_tags(&state.ctx, &actor, id, body.tags).await?,
    ))
}
