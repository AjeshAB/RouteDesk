//! `PUT /api/ticket-targets/{id}`

use axum::{Json, extract::State};
use domain::ticket_targets::{TicketTarget, TicketTargetInput};
use services::ticket_targets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a target.
#[utoipa::path(
    put,
    path = "/ticket-targets/{id}",
    tag = "ticket_targets",
    params(("id" = Uuid, Path)),
    request_body = TicketTargetInput,
    responses((status = 200, body = TicketTarget), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_target(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketTargetInput>,
) -> ApiResult<Json<TicketTarget>> {
    Ok(Json(
        ticket_targets::update_ticket_target(&state.ctx, &actor, id, body).await?,
    ))
}
