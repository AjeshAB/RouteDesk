//! `GET /api/projects/{id}/upcoming-invoices`

use axum::{Json, extract::State};
use domain::invoices::BillingPlan;
use serde::Deserialize;
use services::invoices;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// How far to look ahead.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PreviewQuery {
    /// Number of days, up to 400.
    days: Option<i64>,
}

/// Shows which invoices are coming, and what is missing for others.
#[utoipa::path(
    get,
    path = "/projects/{id}/upcoming-invoices",
    tag = "invoices",
    params(("id" = Uuid, Path), PreviewQuery),
    responses((status = 200, body = BillingPlan), (status = "4XX", body = ErrorBody)),
)]
pub async fn preview_invoices(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<PreviewQuery>,
) -> ApiResult<Json<BillingPlan>> {
    Ok(Json(
        invoices::preview_invoices(&state.ctx, &actor, id, query.days.unwrap_or(90)).await?,
    ))
}
