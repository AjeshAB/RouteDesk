//! What expenses come to.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Sums above a list of expenses.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExpenseSummary {
    /// Sums for each currency.
    pub totals: Vec<ExpenseTotal>,
    /// The list split by type, largest first.
    pub types: Vec<ExpenseTypeTotal>,
}

/// Expenses in one currency, in hundredths (paise). All filters count, but the
/// three fixed spans of time leave out the days that were chosen.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExpenseTotal {
    /// Currency code.
    pub currency: String,
    /// Everything in the list.
    pub listed: i64,
    /// Since the first of this month.
    pub this_month: i64,
    /// The month before.
    pub last_month: i64,
    /// Since the start of the financial year.
    pub this_year: i64,
}

/// Expenses of one type in one currency.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ExpenseTypeTotal {
    /// The type.
    pub type_id: Uuid,
    /// Its name.
    pub type_name: String,
    /// Currency code.
    pub currency: String,
    /// Sum in hundredths (paise).
    pub amount: i64,
}
