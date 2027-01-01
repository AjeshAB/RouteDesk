//! `POST /api/tax-categories`

use axum::{Json, extract::State, http::StatusCode};
use domain::tax::{TaxCategory, TaxCategoryInput};
use services::tax_categories;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a tax category without rates.
#[utoipa::path(
    post,
    path = "/tax-categories",
    tag = "tax-categories",
    request_body = TaxCategoryInput,
    responses((status = 201, body = TaxCategory), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_tax_category(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TaxCategoryInput>,
) -> ApiResult<(StatusCode, Json<TaxCategory>)> {
    let created = tax_categories::create_tax_category(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
