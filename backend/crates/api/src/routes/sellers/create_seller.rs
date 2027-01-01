//! `POST /api/sellers`

use axum::{Json, extract::State, http::StatusCode};
use domain::sellers::{Seller, SellerInput};
use services::sellers;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds one of our registrations.
#[utoipa::path(
    post,
    path = "/sellers",
    tag = "sellers",
    request_body = SellerInput,
    responses((status = 201, body = Seller), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_seller(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<SellerInput>,
) -> ApiResult<(StatusCode, Json<Seller>)> {
    let created = sellers::create_seller(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
