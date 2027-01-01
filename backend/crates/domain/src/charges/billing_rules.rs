//! How a customer is invoiced.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{Validator, stored_enum};

stored_enum! {
    /// What happens if only a part of a period is used.
    pub enum PartPeriod {
        /// The days that were used are charged.
        ByDay = "by_day",
        /// The whole period is charged.
        Full = "full",
        /// Nothing is charged for it.
        Free = "free",
    }
}

stored_enum! {
    /// What goes on one invoice.
    pub enum Grouping {
        /// Everything for the billing profile.
        Profile = "profile",
        /// One invoice per location.
        Location = "location",
        /// One invoice per link.
        Link = "link",
    }
}

/// The invoicing settings of a billing profile.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct BillingRules {
    /// Used for locations that have no billing profile of their own.
    pub is_default: bool,
    /// Our registration on its invoices. Empty for the default one.
    pub seller_id: Option<Uuid>,
    /// A special economic zone or an export, with the paperwork on file.
    pub is_zero_rated: bool,
    /// Day of the month on which periods start. Empty for the day a charge
    /// started, 31 for the last day.
    pub invoice_day: Option<i32>,
    /// What happens with parts of a period.
    pub part_period: PartPeriod,
    /// Days after the invoice date until payment is due.
    pub due_days: i32,
    /// What goes on one invoice.
    pub grouping: Grouping,
    /// Whether invoices are issued without someone checking them first.
    pub is_auto_issue: bool,
}

impl Default for BillingRules {
    fn default() -> Self {
        Self {
            is_default: false,
            seller_id: None,
            is_zero_rated: false,
            invoice_day: None,
            part_period: PartPeriod::ByDay,
            due_days: 15,
            grouping: Grouping::Profile,
            is_auto_issue: false,
        }
    }
}

impl BillingRules {
    /// Adds the problems of these settings to `validator`.
    pub fn check(&self, validator: &mut Validator) {
        validator
            .check(
                "invoice_day",
                self.invoice_day.is_none_or(|day| (1..=31).contains(&day)),
                "Use a day from 1 to 31.",
            )
            .check(
                "due_days",
                (0..=365).contains(&self.due_days),
                "Use a number from 0 to 365.",
            );
    }
}
