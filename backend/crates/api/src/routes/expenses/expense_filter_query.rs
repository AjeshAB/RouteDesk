//! Choosing expenses in the address of a request.

use chrono::NaiveDate;
use domain::expenses::{ExpenseFilter, ExpenseKind};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// Limits the list and its sums.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ExpenseFilterQuery {
    /// Which kind of expenses.
    kind: ExpenseKind,
    /// Part of a description, name, reference, location or project.
    search: Option<String>,
    /// Only this type.
    type_id: Option<Uuid>,
    /// Only for this project.
    project_id: Option<Uuid>,
    /// Only for this location.
    location_id: Option<Uuid>,
    /// Only from this day on.
    from: Option<NaiveDate>,
    /// Only until this day.
    to: Option<NaiveDate>,
}

impl From<ExpenseFilterQuery> for ExpenseFilter {
    fn from(query: ExpenseFilterQuery) -> Self {
        Self {
            kind: query.kind,
            search: query.search.filter(|text| !text.trim().is_empty()),
            type_id: query.type_id,
            project_id: query.project_id,
            location_id: query.location_id,
            from: query.from,
            to: query.to,
        }
    }
}
