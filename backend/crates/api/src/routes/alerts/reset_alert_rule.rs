//! `DELETE /api/alert-rules/{event}`

use axum::{extract::State, http::StatusCode};
use domain::alerts::AlertEvent;
use services::alerts;

use super::owner_query::AlertOwnerQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// Removes the rule of a record, so that the one further up counts again.
#[utoipa::path(
    delete,
    path = "/alert-rules/{event}",
    tag = "alerts",
    params(("event" = AlertEvent, Path), AlertOwnerQuery),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn reset_alert_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(event): ApiPath<AlertEvent>,
    ApiQuery(owner): ApiQuery<AlertOwnerQuery>,
) -> ApiResult<StatusCode> {
    alerts::reset_alert_rule(&state.ctx, &actor, owner.into(), event).await?;
    Ok(StatusCode::NO_CONTENT)
}
