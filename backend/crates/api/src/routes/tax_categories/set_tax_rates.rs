//! `PUT /api/tax-categories/{id}/rates`

use axum::{Json, extract::State};
use domain::tax::{RateSetInput, TaxCategory};
use services::tax_categories;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Sets the rates that apply from a day on.
#[utoipa::path(
    put,
    path = "/tax-categories/{id}/rates",
    tag = "tax-categories",
    params(("id" = Uuid, Path)),
    request_body = RateSetInput,
    responses((status = 200, body = TaxCategory), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_tax_rates(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<RateSetInput>,
) -> ApiResult<Json<TaxCategory>> {
    Ok(Json(
        tax_categories::set_tax_rates(&state.ctx, &actor, id, body).await?,
    ))
}
