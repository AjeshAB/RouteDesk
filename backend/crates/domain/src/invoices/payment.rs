//! Money received for an invoice.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{DomainError, Validator, stored_enum, tidy};

stored_enum! {
    /// How the customer paid.
    pub enum PaymentMethod {
        /// NEFT, RTGS, IMPS or a transfer from abroad.
        BankTransfer = "bank_transfer",
        /// UPI.
        Upi = "upi",
        /// Cheque.
        Cheque = "cheque",
        /// Card.
        Card = "card",
        /// Cash.
        Cash = "cash",
        /// Anything else.
        Other = "other",
    }
}

/// A payment for an invoice.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Payment {
    /// Payment id.
    pub id: Uuid,
    /// The invoice it is for.
    pub invoice_id: Uuid,
    /// What a person entered.
    #[serde(flatten)]
    pub details: PaymentInput,
}

/// What a person enters for a payment.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaymentInput {
    /// Day on which the money arrived.
    pub paid_on: NaiveDate,
    /// How it was paid.
    pub method: PaymentMethod,
    /// Transaction or cheque number.
    pub reference: Option<String>,
    /// Amount received, in hundredths (paise).
    pub amount: i64,
    /// Income tax that the customer held back (TDS), in hundredths.
    #[serde(default)]
    pub withheld: i64,
    /// Internal note.
    pub note: Option<String>,
}

impl PaymentInput {
    /// Cleans and checks the input. `open` is what is left to pay.
    pub fn checked(self, open: i64, today: NaiveDate) -> Result<Self, DomainError> {
        let input = Self {
            reference: tidy(self.reference),
            note: tidy(self.note),
            ..self
        };
        let settled = input.amount.saturating_add(input.withheld);
        Validator::default()
            .check(
                "paid_on",
                input.paid_on <= today,
                "This day is in the future.",
            )
            .check(
                "amount",
                input.amount >= 0 && settled > 0,
                "Enter the amount that was paid.",
            )
            .check("withheld", input.withheld >= 0, "This cannot be negative.")
            .check(
                "amount",
                settled <= open,
                "This is more than what is left to pay.",
            )
            .optional_text("reference", input.reference.as_ref(), 100)
            .optional_text("note", input.note.as_ref(), 500)
            .finish()?;
        Ok(input)
    }
}
