//! `PUT /api/expenses/{id}`

use axum::{Json, extract::State};
use domain::expenses::{Expense, ExpenseInput};
use services::expenses;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes an expense.
#[utoipa::path(
    put,
    path = "/expenses/{id}",
    tag = "expenses",
    params(("id" = Uuid, Path)),
    request_body = ExpenseInput,
    responses((status = 200, body = Expense), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_expense(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<ExpenseInput>,
) -> ApiResult<Json<Expense>> {
    Ok(Json(
        expenses::update_expense(&state.ctx, &actor, id, body).await?,
    ))
}
