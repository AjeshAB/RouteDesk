//! `GET /api/fields`

use axum::{Json, extract::State};
use domain::fields::RecordFields;
use services::fields;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Describes the optional details of every kind of record. Forms are built from it.
#[utoipa::path(
    get,
    path = "/fields",
    tag = "fields",
    responses((status = 200, body = Vec<RecordFields>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_fields(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<RecordFields>>> {
    Ok(Json(fields::list_fields(&state.ctx, &actor).await?))
}
