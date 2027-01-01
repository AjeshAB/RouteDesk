//! `GET /api/expenses/summary`

use axum::{Json, extract::State};
use domain::expenses::ExpenseSummary;
use services::expenses;

use super::expense_filter_query::ExpenseFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Adds up expenses of one kind.
#[utoipa::path(
    get,
    path = "/expenses/summary",
    tag = "expenses",
    params(ExpenseFilterQuery),
    responses((status = 200, body = ExpenseSummary), (status = "4XX", body = ErrorBody)),
)]
pub async fn summarise_expenses(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<ExpenseFilterQuery>,
) -> ApiResult<Json<ExpenseSummary>> {
    Ok(Json(
        expenses::summarise_expenses(&state.ctx, &actor, &filter.into()).await?,
    ))
}
