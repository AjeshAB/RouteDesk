//! `DELETE /api/ticket-rules/{id}`

use axum::{extract::State, http::StatusCode};
use services::ticket_rules;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a rule.
#[utoipa::path(
    delete,
    path = "/ticket-rules/{id}",
    tag = "ticket_rules",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_ticket_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    ticket_rules::delete_ticket_rule(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
