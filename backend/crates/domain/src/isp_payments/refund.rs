//! Money that an ISP pays back, such as for a link that could not be built.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::IspRefundStatus;
use crate::shared::{DomainError, Validator, tidy, tidy_required};

/// A refund for one line of a payment.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IspRefund {
    /// Refund id.
    pub id: Uuid,
    /// The payment it belongs to.
    pub payment_id: Uuid,
    /// The line of that payment.
    pub line_id: Uuid,
    /// Name of the ISP.
    pub isp_name: Option<String>,
    /// Project, location and link.
    pub place: String,
    /// What was paid for.
    pub description: String,
    /// Currency code.
    pub currency: String,
    /// When it was entered.
    pub created_at: DateTime<Utc>,
    /// What a person entered.
    #[serde(flatten)]
    pub details: IspRefundInput,
}

/// What a person enters for a refund.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IspRefundInput {
    /// Where it stands.
    pub status: IspRefundStatus,
    /// Day on which the ISP was asked.
    pub requested_on: NaiveDate,
    /// Amount with tax, in hundredths (paise).
    pub amount: i64,
    /// Why the ISP should pay it back.
    pub reason: String,
    /// Day on which the money arrived or the ISP refused.
    pub settled_on: Option<NaiveDate>,
    /// Transaction number.
    pub reference: Option<String>,
}

impl IspRefundInput {
    /// Cleans and checks the input. `open` is what was paid and not refunded yet.
    pub fn checked(self, open: i64, today: NaiveDate) -> Result<Self, DomainError> {
        let is_open = self.status == IspRefundStatus::Requested;
        let input = Self {
            reason: tidy_required(&self.reason),
            reference: tidy(self.reference),
            settled_on: self.settled_on.filter(|_| !is_open),
            ..self
        };
        Validator::default()
            .text("reason", &input.reason, 500)
            .optional_text("reference", input.reference.as_ref(), 100)
            .check("amount", input.amount > 0, "Enter the amount.")
            .check(
                "amount",
                input.status == IspRefundStatus::Refused || input.amount <= open,
                "This is more than what was paid and not refunded yet.",
            )
            .check(
                "requested_on",
                input.requested_on <= today,
                "This day is in the future.",
            )
            .check(
                "settled_on",
                is_open || input.settled_on.is_some(),
                "Enter the day.",
            )
            .check(
                "settled_on",
                input
                    .settled_on
                    .is_none_or(|day| (input.requested_on..=today).contains(&day)),
                "Use a day between the request and today.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(status: IspRefundStatus, amount: i64, settled_on: Option<&str>) -> IspRefundInput {
        IspRefundInput {
            status,
            requested_on: "2027-01-10".parse().unwrap(),
            amount,
            reason: " Not feasible ".to_owned(),
            settled_on: settled_on.map(|day| day.parse().unwrap()),
            reference: None,
        }
    }

    #[test]
    fn a_refund_is_never_more_than_what_was_paid() {
        let today = "2027-01-20".parse().unwrap();
        let check = |input: IspRefundInput| input.checked(1000, today);
        assert!(check(input(IspRefundStatus::Requested, 1000, None)).is_ok());
        assert!(check(input(IspRefundStatus::Requested, 1001, None)).is_err());
        assert!(check(input(IspRefundStatus::Received, 1000, None)).is_err());
        assert!(check(input(IspRefundStatus::Received, 1000, Some("2027-01-09"))).is_err());
        let received = check(input(IspRefundStatus::Received, 1000, Some("2027-01-15"))).unwrap();
        assert_eq!(received.reason, "Not feasible");
    }

    #[test]
    fn an_open_request_has_no_day_of_arrival() {
        let open = input(IspRefundStatus::Requested, 5, Some("2027-01-15"));
        let checked = open.checked(5, "2027-01-20".parse().unwrap()).unwrap();
        assert_eq!(checked.settled_on, None);
    }
}
