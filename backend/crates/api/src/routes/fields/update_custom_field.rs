//! `PUT /api/custom-fields/{id}`

use axum::{Json, extract::State};
use domain::fields::{CustomField, CustomFieldInput};
use services::fields;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Renames, moves, hides or requires a field that an administrator added.
#[utoipa::path(
    put,
    path = "/custom-fields/{id}",
    tag = "fields",
    params(("id" = Uuid, Path)),
    request_body = CustomFieldInput,
    responses((status = 200, body = CustomField), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_custom_field(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CustomFieldInput>,
) -> ApiResult<Json<CustomField>> {
    Ok(Json(
        fields::update_custom_field(&state.ctx, &actor, id, body).await?,
    ))
}
