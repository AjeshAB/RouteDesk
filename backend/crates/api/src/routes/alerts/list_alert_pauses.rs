//! `GET /api/alert-pauses`

use axum::{Json, extract::State};
use domain::alerts::AlertPause;
use services::alerts;

use super::owner_query::AlertOwnerQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Lists the running pauses that reach a record.
#[utoipa::path(
    get,
    path = "/alert-pauses",
    tag = "alerts",
    params(AlertOwnerQuery),
    responses((status = 200, body = Vec<AlertPause>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_alert_pauses(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<AlertOwnerQuery>,
) -> ApiResult<Json<Vec<AlertPause>>> {
    Ok(Json(
        alerts::list_alert_pauses(&state.ctx, &actor, owner.into()).await?,
    ))
}
