//! `GET /api/alert-recipients`

use axum::{Json, extract::State};
use domain::alerts::RecipientOptions;
use services::alerts;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists the staff and staff roles that a rule can name.
#[utoipa::path(
    get,
    path = "/alert-recipients",
    tag = "alerts",
    responses((status = 200, body = RecipientOptions), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_recipient_options(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<RecipientOptions>> {
    Ok(Json(
        alerts::list_recipient_options(&state.ctx, &actor).await?,
    ))
}
