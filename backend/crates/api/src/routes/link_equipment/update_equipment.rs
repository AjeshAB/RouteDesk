//! `PUT /api/equipment/{id}`

use axum::{Json, extract::State};
use domain::links::{Equipment, EquipmentInput};
use services::link_equipment;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a device.
#[utoipa::path(
    put,
    path = "/equipment/{id}",
    tag = "link_equipment",
    params(("id" = Uuid, Path)),
    request_body = EquipmentInput,
    responses((status = 200, body = Equipment), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_equipment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<EquipmentInput>,
) -> ApiResult<Json<Equipment>> {
    Ok(Json(
        link_equipment::update_equipment(&state.ctx, &actor, id, body).await?,
    ))
}
