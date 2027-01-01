//! Money paid to an ISP.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{IspPaymentStatus, IspRefund};
use crate::{
    invoices::PaymentMethod,
    shared::{DomainError, Validator, tidy, tidy_required},
};

/// Most lines of one payment.
const MAX_LINES: usize = 200;
/// Largest amount of one line, in hundredths.
const MAX_AMOUNT: i64 = 100_000_000_000;

/// A payment in a list.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IspPayment {
    /// Payment id.
    pub id: Uuid,
    /// Whether it counts.
    pub status: IspPaymentStatus,
    /// Who was paid.
    pub isp_id: Option<Uuid>,
    /// Name of who was paid.
    pub isp_name: Option<String>,
    /// What it was for, in a few words.
    pub summary: String,
    /// Projects and locations it was for.
    pub places: String,
    /// Number of lines.
    pub line_count: i64,
    /// Day on which it was paid, or settled without a payment.
    pub paid_on: NaiveDate,
    /// How it was paid.
    pub method: Option<PaymentMethod>,
    /// Transaction or cheque number.
    pub reference: Option<String>,
    /// Number of the ISP's invoice.
    pub bill_number: Option<String>,
    /// Date of the ISP's invoice.
    pub billed_on: Option<NaiveDate>,
    /// Currency code.
    pub currency: String,
    /// Before tax, in hundredths (paise).
    pub net: i64,
    /// Tax.
    pub tax: i64,
    /// Income tax that we held back (TDS). The ISP received this much less.
    pub withheld: i64,
    /// Money that came back.
    pub refunded: i64,
    /// Internal note.
    pub note: Option<String>,
    /// Why it was waived or rejected.
    pub reason: Option<String>,
    /// Whether the ISP's invoice was added as a file.
    pub has_bill: bool,
    /// Who entered it.
    pub created_by_name: Option<String>,
    /// When it was entered.
    pub created_at: DateTime<Utc>,
}

/// A payment with everything about it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IspPaymentDetails {
    /// The row in the list.
    #[serde(flatten)]
    pub payment: IspPayment,
    /// What it was for.
    pub lines: Vec<IspPaymentLine>,
    /// Refunds, oldest first.
    pub refunds: Vec<IspRefund>,
}

/// One charge and period that was paid.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IspPaymentLine {
    /// Line id.
    pub id: Uuid,
    /// What it was for, in words.
    pub description: String,
    /// Project.
    pub project_id: Uuid,
    /// Link.
    pub link_id: Option<Uuid>,
    /// Project, location and link.
    pub place: String,
    /// Day by which it had to be paid.
    pub due_on: NaiveDate,
    /// What was paid.
    #[serde(flatten)]
    pub details: IspPaymentLineInput,
}

/// A stretch of time of one charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct PaidPeriod {
    /// The charge.
    pub charge_id: Uuid,
    /// First day.
    pub period_start: NaiveDate,
    /// Last day.
    pub period_end: NaiveDate,
}

/// What a person enters for one charge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct IspPaymentLineInput {
    /// What it settles.
    #[serde(flatten)]
    pub period: PaidPeriod,
    /// Before tax, in hundredths (paise).
    pub net: i64,
    /// Tax.
    pub tax: i64,
}

/// What a person enters for a payment.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct IspPaymentInput {
    /// Who was paid.
    pub isp_id: Uuid,
    /// Day on which it was paid.
    pub paid_on: NaiveDate,
    /// How it was paid.
    pub method: PaymentMethod,
    /// Transaction or cheque number.
    pub reference: Option<String>,
    /// Number of the ISP's invoice.
    pub bill_number: Option<String>,
    /// Date of the ISP's invoice.
    pub billed_on: Option<NaiveDate>,
    /// Income tax that we held back (TDS), in hundredths.
    #[serde(default)]
    pub withheld: i64,
    /// Internal note.
    pub note: Option<String>,
    /// What it was for. When a payment is changed, these are its lines in the same
    /// order.
    pub lines: Vec<IspPaymentLineInput>,
}

/// What a person enters if there is nothing to pay.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct IspWaiverInput {
    /// Why, such as "Paid before we used RouteDesk".
    pub reason: String,
    /// What needs no payment.
    pub periods: Vec<PaidPeriod>,
}

/// Why a payment does not count.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct IspRejectionInput {
    /// The reason.
    pub reason: String,
}

impl IspPaymentInput {
    /// Cleans and checks the input.
    pub fn checked(self, today: NaiveDate) -> Result<Self, DomainError> {
        let input = Self {
            reference: tidy(self.reference),
            bill_number: tidy(self.bill_number),
            note: tidy(self.note),
            ..self
        };
        let mut validator = Validator::default();
        check_periods(&mut validator, input.lines.iter().map(|line| &line.period));
        for (index, line) in input.lines.iter().enumerate() {
            for (name, amount) in [("net", line.net), ("tax", line.tax)] {
                validator.check(
                    format!("lines.{index}.{name}"),
                    (0..=MAX_AMOUNT).contains(&amount),
                    "Enter an amount that is not negative.",
                );
            }
        }
        // Each is checked above, but the sum is used even if one is wrong.
        let total = input.lines.iter().fold(0_i64, |sum, line| {
            sum.saturating_add(line.net).saturating_add(line.tax)
        });
        validator
            .check("lines", total > 0, "Enter the amount that was paid.")
            .check(
                "paid_on",
                input.paid_on <= today,
                "This day is in the future.",
            )
            .check("withheld", input.withheld >= 0, "This cannot be negative.")
            .check(
                "withheld",
                input.withheld <= total,
                "This is more than the whole amount.",
            )
            .optional_text("reference", input.reference.as_ref(), 100)
            .optional_text("bill_number", input.bill_number.as_ref(), 100)
            .optional_text("note", input.note.as_ref(), 500)
            .finish()?;
        Ok(input)
    }
}

impl IspWaiverInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            reason: tidy_required(&self.reason),
            ..self
        };
        let mut validator = Validator::default();
        check_periods(&mut validator, input.periods.iter());
        validator.text("reason", &input.reason, 500).finish()?;
        Ok(input)
    }
}

impl IspRejectionInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            reason: tidy_required(&self.reason),
        };
        Validator::default()
            .text("reason", &input.reason, 500)
            .finish()?;
        Ok(input)
    }
}

/// Checks what a payment settles.
fn check_periods<'a>(
    validator: &mut Validator,
    periods: impl ExactSizeIterator<Item = &'a PaidPeriod>,
) {
    validator.check(
        "lines",
        (1..=MAX_LINES).contains(&periods.len()),
        &format!("Choose between 1 and {MAX_LINES} payments."),
    );
    for (index, period) in periods.enumerate() {
        validator.check(
            format!("lines.{index}.period_end"),
            period.period_end >= period.period_start,
            "The last day cannot be before the first.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payment() -> IspPaymentInput {
        IspPaymentInput {
            isp_id: Uuid::nil(),
            paid_on: "2027-01-10".parse().unwrap(),
            method: PaymentMethod::Upi,
            reference: Some("  ".to_owned()),
            bill_number: None,
            billed_on: None,
            withheld: 0,
            note: None,
            lines: vec![IspPaymentLineInput {
                period: PaidPeriod {
                    charge_id: Uuid::nil(),
                    period_start: "2027-01-01".parse().unwrap(),
                    period_end: "2027-01-31".parse().unwrap(),
                },
                net: 1000,
                tax: 180,
            }],
        }
    }

    /// Names of the fields that are refused.
    fn problems(input: IspPaymentInput) -> Vec<String> {
        match input.checked("2027-01-10".parse().unwrap()) {
            Err(DomainError::Validation(fields)) => {
                fields.keys().map(|name| name.to_string()).collect()
            }
            _ => Vec::new(),
        }
    }

    #[test]
    fn a_payment_needs_an_amount_and_sensible_days() {
        assert!(problems(payment()).is_empty());
        let mut free = payment();
        (free.lines[0].net, free.lines[0].tax) = (0, 0);
        assert_eq!(problems(free), ["lines"]);
        let mut wrong = payment();
        wrong.paid_on = "2027-01-11".parse().unwrap();
        wrong.lines[0].period.period_end = "2026-12-31".parse().unwrap();
        wrong.withheld = 1181;
        assert_eq!(
            problems(wrong),
            ["lines.0.period_end", "paid_on", "withheld"]
        );
        let mut empty = payment();
        empty.lines.clear();
        assert_eq!(problems(empty), ["lines"]);
    }
}
