//! `POST /api/expenses`

use axum::{Json, extract::State, http::StatusCode};
use domain::expenses::{Expense, ExpenseInput};
use services::expenses;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds an expense.
#[utoipa::path(
    post,
    path = "/expenses",
    tag = "expenses",
    request_body = ExpenseInput,
    responses((status = 201, body = Expense), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_expense(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<ExpenseInput>,
) -> ApiResult<(StatusCode, Json<Expense>)> {
    let created = expenses::create_expense(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
