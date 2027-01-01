//! `GET /api/list-options`

use axum::{Json, extract::State};
use domain::lists::ListOption;
use services::lists;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists the choices of every list, in order.
#[utoipa::path(
    get,
    path = "/list-options",
    tag = "lists",
    responses((status = 200, body = Vec<ListOption>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_options(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<ListOption>>> {
    Ok(Json(lists::list_options(&state.ctx, &actor).await?))
}
