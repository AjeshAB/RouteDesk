//! `POST /api/custom-fields`

use axum::{Json, extract::State, http::StatusCode};
use domain::fields::{CustomField, NewCustomField};
use services::fields;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a field to a kind of record.
#[utoipa::path(
    post,
    path = "/custom-fields",
    tag = "fields",
    request_body = NewCustomField,
    responses((status = 201, body = CustomField), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_custom_field(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewCustomField>,
) -> ApiResult<(StatusCode, Json<CustomField>)> {
    let created = fields::create_custom_field(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
