//! `POST /api/alert-pauses`

use axum::{extract::State, http::StatusCode};
use domain::alerts::AlertPauseInput;
use services::alerts;

use super::owner_query::AlertOwnerQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiQuery, CurrentUser},
    state::AppState,
};

/// Keeps alerts about a record quiet for a while.
#[utoipa::path(
    post,
    path = "/alert-pauses",
    tag = "alerts",
    params(AlertOwnerQuery),
    request_body = AlertPauseInput,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn start_alert_pause(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<AlertOwnerQuery>,
    ApiJson(body): ApiJson<AlertPauseInput>,
) -> ApiResult<StatusCode> {
    alerts::start_alert_pause(&state.ctx, &actor, owner.into(), body).await?;
    Ok(StatusCode::NO_CONTENT)
}
