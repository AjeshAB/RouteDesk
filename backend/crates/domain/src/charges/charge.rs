//! One price.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Cycle, CycleUnit, Timing};
use crate::shared::{DomainError, Validator, percent_of, share_of, stored_enum, tidy};

stored_enum! {
    /// Kind of record a charge belongs to.
    pub enum ChargeOwnerKind {
        /// The whole project.
        Project = "project",
        /// One location.
        Location = "location",
        /// One link.
        Link = "link",
    }
}

stored_enum! {
    /// Who pays.
    pub enum ChargeSide {
        /// The customer pays us.
        Customer = "customer",
        /// We pay the ISP. Customers never see these.
        Isp = "isp",
    }
}

/// The record a charge belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ChargeOwner {
    /// Kind of record.
    pub kind: ChargeOwnerKind,
    /// Its id.
    pub id: Uuid,
}

impl ChargeOwner {
    /// The id if the owner is of the given kind. Each kind has its own column.
    pub fn id_if(self, kind: ChargeOwnerKind) -> Option<Uuid> {
        (self.kind == kind).then_some(self.id)
    }
}

/// A price on a project, location or link.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Charge {
    /// Charge id.
    pub id: Uuid,
    /// The record it belongs to.
    #[serde(skip)]
    pub owner: ChargeOwner,
    /// Name of its type.
    pub type_name: String,
    /// Name of its tax category.
    pub tax_category_name: Option<String>,
    /// Last day that was invoiced.
    pub billed_until: Option<NaiveDate>,
    /// What a person entered.
    #[serde(flatten)]
    pub details: ChargeInput,
}

/// What a person enters for a charge.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChargeInput {
    /// Who pays.
    pub side: ChargeSide,
    /// What it is for, from the list of charge types.
    pub type_id: Uuid,
    /// How it is taxed. Required for what customers pay.
    pub tax_category_id: Option<Uuid>,
    /// Text for the invoice. Empty for the name of the type.
    pub description: Option<String>,
    /// Three-letter currency code.
    pub currency: String,
    /// Price before tax for one piece, in hundredths (paise).
    pub amount: i64,
    /// Number of pieces, such as static IP addresses.
    pub quantity: i32,
    /// Discount in hundredths of a percent: 1000 is 10%.
    #[serde(default)]
    pub discount_bp: i32,
    /// How often it repeats.
    pub cycle: Cycle,
    /// First day to charge for.
    pub starts_on: NaiveDate,
    /// Last day to charge for.
    pub ends_on: Option<NaiveDate>,
}

impl ChargeInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let mut input = Self {
            description: tidy(self.description),
            currency: self.currency.trim().to_uppercase(),
            ..self
        };
        if input.cycle.unit == CycleUnit::Once {
            input.cycle = Cycle {
                unit: CycleUnit::Once,
                price_every: 1,
                bill_every: 1,
                timing: Timing::Advance,
            };
            input.ends_on = None;
        }
        let Cycle {
            price_every,
            bill_every,
            ..
        } = input.cycle;
        Validator::default()
            .optional_text("description", input.description.as_ref(), 200)
            .check(
                "tax_category_id",
                input.side == ChargeSide::Isp || input.tax_category_id.is_some(),
                "Choose how this is taxed.",
            )
            .check(
                "currency",
                input.currency.len() == 3
                    && input.currency.chars().all(|c| c.is_ascii_uppercase()),
                "Use a three-letter currency code, such as INR.",
            )
            .check(
                "amount",
                (0..=100_000_000_000).contains(&input.amount),
                "Enter an amount that is not negative.",
            )
            .check(
                "quantity",
                (1..=100_000).contains(&input.quantity),
                "Use a whole number from 1.",
            )
            .check(
                "discount_bp",
                (0..=10_000).contains(&input.discount_bp),
                "Use a percentage from 0 to 100.",
            )
            .check(
                "price_every",
                (1..=1000).contains(&price_every),
                "Use a number from 1 to 1000.",
            )
            .check(
                "bill_every",
                (1..=1000).contains(&bill_every) && bill_every % price_every.max(1) == 0,
                "An invoice has to cover whole price periods, such as 3 months for a monthly price.",
            )
            .check(
                "ends_on",
                input.ends_on.is_none_or(|end| end >= input.starts_on),
                "The last day cannot be before the first.",
            )
            .finish()?;
        Ok(input)
    }

    /// The amount before tax for `times` price periods, as a fraction.
    pub fn net_for(&self, times: (i64, i64)) -> i64 {
        let full = share_of(self.amount * i64::from(self.quantity), times.0, times.1);
        full - percent_of(full, self.discount_bp)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// ₹2,000 a month, invoiced every three months.
    pub(crate) fn plan() -> ChargeInput {
        ChargeInput {
            side: ChargeSide::Customer,
            type_id: Uuid::nil(),
            tax_category_id: Some(Uuid::nil()),
            description: None,
            currency: "INR".to_owned(),
            amount: 200_000,
            quantity: 1,
            discount_bp: 0,
            cycle: Cycle {
                unit: CycleUnit::Month,
                price_every: 1,
                bill_every: 3,
                timing: Timing::Advance,
            },
            starts_on: "2027-01-01".parse().unwrap(),
            ends_on: None,
        }
    }

    #[test]
    fn calculates_with_quantity_part_and_discount() {
        assert_eq!(plan().net_for((3, 1)), 600_000);
        assert_eq!(plan().net_for((15, 31)), 96_774);
        let discounted = ChargeInput {
            quantity: 2,
            discount_bp: 1000,
            ..plan()
        };
        assert_eq!(discounted.net_for((1, 1)), 360_000);
    }

    #[test]
    fn an_invoice_covers_whole_price_periods() {
        let mut yearly = plan();
        yearly.cycle.price_every = 12;
        assert!(yearly.clone().checked().is_err());
        yearly.cycle.bill_every = 24;
        assert!(yearly.checked().is_ok());
    }

    #[test]
    fn only_isp_costs_can_go_without_a_tax_category() {
        let untaxed = ChargeInput {
            tax_category_id: None,
            ..plan()
        };
        assert!(untaxed.clone().checked().is_err());
        let cost = ChargeInput {
            side: ChargeSide::Isp,
            ..untaxed
        };
        assert!(cost.checked().is_ok());
    }
}
