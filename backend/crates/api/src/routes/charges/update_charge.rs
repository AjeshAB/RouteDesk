//! `PUT /api/charges/{id}`

use axum::{Json, extract::State};
use domain::charges::{Charge, ChargeInput};
use services::charges;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a charge. Existing invoices keep the old price.
#[utoipa::path(
    put,
    path = "/charges/{id}",
    tag = "charges",
    params(("id" = Uuid, Path)),
    request_body = ChargeInput,
    responses((status = 200, body = Charge), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_charge(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<ChargeInput>,
) -> ApiResult<Json<Charge>> {
    Ok(Json(
        charges::update_charge(&state.ctx, &actor, id, body).await?,
    ))
}
