//! What the office spends, and one-off payments for a location.

mod create_expense;
mod delete_expense;
mod expense_filter_query;
mod get_expense;
mod list_expenses;
mod summarise_expenses;
mod update_expense;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_expenses::list_expenses,
            create_expense::create_expense
        ))
        .routes(routes!(summarise_expenses::summarise_expenses))
        .routes(routes!(
            get_expense::get_expense,
            update_expense::update_expense,
            delete_expense::delete_expense
        ))
}
