//! `PUT /api/alert-rules/{event}`

use axum::{extract::State, http::StatusCode};
use domain::alerts::{AlertEvent, AlertRuleInput};
use services::alerts;

use super::owner_query::AlertOwnerQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// Sets the rule of a record for an event.
#[utoipa::path(
    put,
    path = "/alert-rules/{event}",
    tag = "alerts",
    params(("event" = AlertEvent, Path), AlertOwnerQuery),
    request_body = AlertRuleInput,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_alert_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(event): ApiPath<AlertEvent>,
    ApiQuery(owner): ApiQuery<AlertOwnerQuery>,
    ApiJson(body): ApiJson<AlertRuleInput>,
) -> ApiResult<StatusCode> {
    alerts::set_alert_rule(&state.ctx, &actor, owner.into(), event, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
