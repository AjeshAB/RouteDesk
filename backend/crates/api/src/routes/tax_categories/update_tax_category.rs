//! `PUT /api/tax-categories/{id}`

use axum::{Json, extract::State};
use domain::tax::{TaxCategory, TaxCategoryInput};
use services::tax_categories;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a tax category.
#[utoipa::path(
    put,
    path = "/tax-categories/{id}",
    tag = "tax-categories",
    params(("id" = Uuid, Path)),
    request_body = TaxCategoryInput,
    responses((status = 200, body = TaxCategory), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_tax_category(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TaxCategoryInput>,
) -> ApiResult<Json<TaxCategory>> {
    Ok(Json(
        tax_categories::update_tax_category(&state.ctx, &actor, id, body).await?,
    ))
}
