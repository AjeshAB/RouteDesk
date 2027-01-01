//! `PUT /api/sellers/{id}`

use axum::{Json, extract::State};
use domain::sellers::{Seller, SellerInput};
use services::sellers;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes one of our registrations.
#[utoipa::path(
    put,
    path = "/sellers/{id}",
    tag = "sellers",
    params(("id" = Uuid, Path)),
    request_body = SellerInput,
    responses((status = 200, body = Seller), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_seller(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<SellerInput>,
) -> ApiResult<Json<Seller>> {
    Ok(Json(
        sellers::update_seller(&state.ctx, &actor, id, body).await?,
    ))
}
