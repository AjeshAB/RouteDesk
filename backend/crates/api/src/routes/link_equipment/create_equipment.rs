//! `POST /api/links/{id}/equipment`

use axum::{Json, extract::State, http::StatusCode};
use domain::links::{Equipment, EquipmentInput};
use services::link_equipment;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Adds a device to a link.
#[utoipa::path(
    post,
    path = "/links/{id}/equipment",
    tag = "link_equipment",
    params(("id" = Uuid, Path)),
    request_body = EquipmentInput,
    responses((status = 201, body = Equipment), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_equipment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<EquipmentInput>,
) -> ApiResult<(StatusCode, Json<Equipment>)> {
    let created = link_equipment::create_equipment(&state.ctx, &actor, id, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
