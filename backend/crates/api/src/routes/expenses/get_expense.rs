//! `GET /api/expenses/{id}`

use axum::{Json, extract::State};
use domain::expenses::Expense;
use services::expenses;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Loads an expense.
#[utoipa::path(
    get,
    path = "/expenses/{id}",
    tag = "expenses",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Expense), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_expense(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Expense>> {
    Ok(Json(expenses::get_expense(&state.ctx, &actor, id).await?))
}
