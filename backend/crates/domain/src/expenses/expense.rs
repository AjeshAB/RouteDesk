//! One expense.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    access::{
        Permission,
        catalogue::{location_expenses, office_expenses},
    },
    invoices::PaymentMethod,
    lists::ListKey,
    shared::{DomainError, Validator, stored_enum, tidy, tidy_required},
};

stored_enum! {
    /// What an expense is for. Each kind has its own types and permissions.
    pub enum ExpenseKind {
        /// Our own office.
        Office = "office",
        /// A customer's location.
        Location = "location",
    }
}

impl ExpenseKind {
    /// Every kind.
    pub const ALL: [Self; 2] = [Self::Office, Self::Location];

    /// What it takes to see them.
    pub fn view(self) -> Permission {
        match self {
            Self::Office => office_expenses::VIEW,
            Self::Location => location_expenses::VIEW,
        }
    }

    /// What it takes to add one.
    pub fn create(self) -> Permission {
        match self {
            Self::Office => office_expenses::CREATE,
            Self::Location => location_expenses::CREATE,
        }
    }

    /// What it takes to change one.
    pub fn edit(self) -> Permission {
        match self {
            Self::Office => office_expenses::EDIT,
            Self::Location => location_expenses::EDIT,
        }
    }

    /// What it takes to remove one.
    pub fn delete(self) -> Permission {
        match self {
            Self::Office => office_expenses::DELETE,
            Self::Location => location_expenses::DELETE,
        }
    }

    /// The list with its types.
    pub fn types(self) -> ListKey {
        match self {
            Self::Office => ListKey::OfficeExpenseType,
            Self::Location => ListKey::LocationExpenseType,
        }
    }
}

/// Money that was spent.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Expense {
    /// Expense id.
    pub id: Uuid,
    /// Name of its type.
    pub type_name: String,
    /// Name of the location.
    pub location_name: Option<String>,
    /// Project of the location.
    pub project_id: Option<Uuid>,
    /// Name of that project.
    pub project_name: Option<String>,
    /// Number of files, such as screenshots and bills.
    pub file_count: i64,
    /// Who entered it.
    pub created_by_name: Option<String>,
    /// When it was entered.
    pub created_at: DateTime<Utc>,
    /// What a person entered.
    #[serde(flatten)]
    pub details: ExpenseInput,
}

/// What a person enters for an expense.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExpenseInput {
    /// What it is for. Cannot be changed later.
    pub kind: ExpenseKind,
    /// The location. Required for that kind, and only used there.
    pub location_id: Option<Uuid>,
    /// Its type, from the list for its kind.
    pub type_id: Uuid,
    /// Day on which the money was spent.
    pub spent_on: NaiveDate,
    /// What it was for, in words.
    pub description: String,
    /// Three-letter currency code.
    pub currency: String,
    /// Amount with tax, in hundredths (paise).
    pub amount: i64,
    /// Who received the money.
    pub paid_to: Option<String>,
    /// How it was paid.
    pub method: PaymentMethod,
    /// Transaction or bill number.
    pub reference: Option<String>,
}

impl ExpenseInput {
    /// Cleans and checks the input.
    pub fn checked(self, today: NaiveDate) -> Result<Self, DomainError> {
        let input = Self {
            location_id: self
                .location_id
                .filter(|_| self.kind == ExpenseKind::Location),
            description: tidy_required(&self.description),
            currency: self.currency.trim().to_uppercase(),
            paid_to: tidy(self.paid_to),
            reference: tidy(self.reference),
            ..self
        };
        Validator::default()
            .text("description", &input.description, 500)
            .optional_text("paid_to", input.paid_to.as_ref(), 200)
            .optional_text("reference", input.reference.as_ref(), 100)
            .check(
                "location_id",
                input.kind == ExpenseKind::Office || input.location_id.is_some(),
                "Choose a location.",
            )
            .check(
                "spent_on",
                input.spent_on <= today,
                "This day is in the future.",
            )
            .check(
                "amount",
                (1..=100_000_000_000).contains(&input.amount),
                "Enter the amount.",
            )
            .check(
                "currency",
                input.currency.len() == 3 && input.currency.chars().all(|c| c.is_ascii_uppercase()),
                "Use a three-letter currency code, such as INR.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(kind: ExpenseKind, location_id: Option<Uuid>) -> ExpenseInput {
        ExpenseInput {
            kind,
            location_id,
            type_id: Uuid::nil(),
            spent_on: "2027-01-01".parse().unwrap(),
            description: " Tea ".to_owned(),
            currency: "inr".to_owned(),
            amount: 100,
            paid_to: None,
            method: PaymentMethod::Cash,
            reference: None,
        }
    }

    #[test]
    fn only_expenses_of_locations_have_one() {
        let today = "2027-01-01".parse().unwrap();
        let office = input(ExpenseKind::Office, Some(Uuid::nil()));
        assert_eq!(office.checked(today).unwrap().location_id, None);
        assert!(input(ExpenseKind::Location, None).checked(today).is_err());
        let location = input(ExpenseKind::Location, Some(Uuid::nil()));
        let checked = location.checked(today).unwrap();
        assert_eq!(
            (checked.description.as_str(), checked.currency.as_str()),
            ("Tea", "INR")
        );
    }

    #[test]
    fn money_cannot_be_spent_tomorrow() {
        let yesterday = "2026-12-31".parse().unwrap();
        assert!(input(ExpenseKind::Office, None).checked(yesterday).is_err());
    }
}
