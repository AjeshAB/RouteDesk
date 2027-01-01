//! `PUT /api/fields/{record}/{key}`

use axum::{Json, extract::State};
use domain::fields::{FieldRule, RecordKind};
use services::fields;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Shows, hides or requires a built-in field.
#[utoipa::path(
    put,
    path = "/fields/{record}/{key}",
    tag = "fields",
    params(("record" = RecordKind, Path), ("key" = String, Path)),
    request_body = FieldRule,
    responses((status = 200, body = FieldRule), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_field_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath((record, key)): ApiPath<(RecordKind, String)>,
    ApiJson(body): ApiJson<FieldRule>,
) -> ApiResult<Json<FieldRule>> {
    Ok(Json(
        fields::set_field_rule(&state.ctx, &actor, record, &key, body).await?,
    ))
}
