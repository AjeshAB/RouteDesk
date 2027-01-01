//! Narrowing down the list.

use chrono::NaiveDate;
use uuid::Uuid;

use super::ExpenseKind;

/// Limits a list of expenses.
#[derive(Debug, Clone)]
pub struct ExpenseFilter {
    /// Which kind. Each has a list of its own.
    pub kind: ExpenseKind,
    /// Part of a description, name, reference, location or project.
    pub search: Option<String>,
    /// Only this type.
    pub type_id: Option<Uuid>,
    /// Only for this project.
    pub project_id: Option<Uuid>,
    /// Only for this location.
    pub location_id: Option<Uuid>,
    /// Only from this day on.
    pub from: Option<NaiveDate>,
    /// Only until this day.
    pub to: Option<NaiveDate>,
}
