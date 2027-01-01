//! `GET /api/links/{id}/equipment`

use axum::{Json, extract::State};
use domain::links::Equipment;
use services::link_equipment;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists the devices of a link.
#[utoipa::path(
    get,
    path = "/links/{id}/equipment",
    tag = "link_equipment",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<Equipment>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_equipment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<Equipment>>> {
    Ok(Json(
        link_equipment::list_equipment(&state.ctx, &actor, id).await?,
    ))
}
