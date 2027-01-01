//! `POST /api/charges`

use axum::{Json, extract::State, http::StatusCode};
use domain::charges::{Charge, ChargeInput, ChargeOwner};
use serde::Deserialize;
use services::charges;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// A new charge and the record it belongs to.
#[derive(Deserialize, ToSchema)]
pub struct NewChargeRequest {
    /// The record.
    owner: ChargeOwner,
    /// The price.
    charge: ChargeInput,
}

/// Adds a charge to a project, location or link.
#[utoipa::path(
    post,
    path = "/charges",
    tag = "charges",
    request_body = NewChargeRequest,
    responses((status = 201, body = Charge), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_charge(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewChargeRequest>,
) -> ApiResult<(StatusCode, Json<Charge>)> {
    let created = charges::create_charge(&state.ctx, &actor, body.owner, body.charge).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
