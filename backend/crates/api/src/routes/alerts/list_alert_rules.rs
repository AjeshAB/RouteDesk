//! `GET /api/alert-rules`

use axum::{Json, extract::State};
use domain::alerts::EffectiveAlertRule;
use services::alerts;

use super::owner_query::AlertOwnerQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Lists the rule that counts for each event, and where it was set.
#[utoipa::path(
    get,
    path = "/alert-rules",
    tag = "alerts",
    params(AlertOwnerQuery),
    responses((status = 200, body = Vec<EffectiveAlertRule>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_alert_rules(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<AlertOwnerQuery>,
) -> ApiResult<Json<Vec<EffectiveAlertRule>>> {
    Ok(Json(
        alerts::list_alert_rules(&state.ctx, &actor, owner.into()).await?,
    ))
}
