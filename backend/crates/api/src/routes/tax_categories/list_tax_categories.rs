//! `GET /api/tax-categories`

use axum::{Json, extract::State};
use domain::tax::TaxCategory;
use services::tax_categories;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists tax categories with every rate they had.
#[utoipa::path(
    get,
    path = "/tax-categories",
    tag = "tax-categories",
    responses((status = 200, body = Vec<TaxCategory>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_tax_categories(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TaxCategory>>> {
    Ok(Json(
        tax_categories::list_tax_categories(&state.ctx, &actor).await?,
    ))
}
