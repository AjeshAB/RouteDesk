//! `GET /api/expenses`

use axum::{Json, extract::State};
use domain::{
    expenses::Expense,
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::expenses;
use utoipa::IntoParams;

use super::expense_filter_query::ExpenseFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Which page of the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists expenses of one kind, newest first.
#[utoipa::path(
    get,
    path = "/expenses",
    tag = "expenses",
    params(ExpenseFilterQuery, PageQuery),
    responses((status = 200, body = Page<Expense>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_expenses(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<ExpenseFilterQuery>,
    ApiQuery(page): ApiQuery<PageQuery>,
) -> ApiResult<Json<Page<Expense>>> {
    let page = PageRequest::new(page.page, page.page_size);
    Ok(Json(
        expenses::list_expenses(&state.ctx, &actor, &filter.into(), page).await?,
    ))
}
