//! Kinds of sales and their rates.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{PlaceRule, Situation};
use crate::shared::{DomainError, Validator, tidy, tidy_required};

/// A kind of sale, such as internet service, with every rate it ever had.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TaxCategory {
    /// Category id.
    pub id: Uuid,
    /// Country whose tax this is.
    pub country_code: String,
    /// Name shown to staff.
    pub name: String,
    /// Code that the country asks for on invoices: SAC or HSN in India.
    pub service_code: Option<String>,
    /// Whose state decides about the tax.
    pub place_rule: PlaceRule,
    /// Whether it is offered for new charges.
    pub is_active: bool,
    /// Rates, newest set first.
    pub rates: Vec<TaxRate>,
}

/// One tax in one situation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TaxRate {
    /// First day of the set it belongs to. The set lasts until the next one.
    pub valid_from: NaiveDate,
    /// When it applies.
    pub situation: Situation,
    /// Name of the tax, such as CGST.
    pub name: String,
    /// Hundredths of a percent: 900 is 9%.
    pub rate_bp: i32,
}

impl TaxCategory {
    /// The taxes on a sale on `date`. Empty if nothing is taxed.
    pub fn rates_on(&self, date: NaiveDate, situation: Situation) -> Vec<&TaxRate> {
        let set = self
            .rates
            .iter()
            .map(|rate| rate.valid_from)
            .filter(|start| *start <= date)
            .max();
        self.rates
            .iter()
            .filter(|rate| Some(rate.valid_from) == set && rate.situation == situation)
            .collect()
    }
}

/// What an administrator enters for a category.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TaxCategoryInput {
    /// Country whose tax this is. Cannot be changed later.
    pub country_code: String,
    /// Name shown to staff.
    pub name: String,
    /// Code for invoices.
    pub service_code: Option<String>,
    /// Whose state decides about the tax.
    pub place_rule: PlaceRule,
    /// Whether it is offered for new charges.
    pub is_active: bool,
}

impl TaxCategoryInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            service_code: tidy(self.service_code),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 80)
            .optional_text("service_code", input.service_code.as_ref(), 12)
            .finish()?;
        Ok(input)
    }
}

/// New rates from a day on. Replaces a set that starts on the same day.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RateSetInput {
    /// First day of the new rates.
    pub valid_from: NaiveDate,
    /// Every tax in every situation. A situation that is left out is not taxed.
    pub rates: Vec<RateInput>,
}

/// One tax in a new set.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RateInput {
    /// When it applies.
    pub situation: Situation,
    /// Name of the tax.
    pub name: String,
    /// Hundredths of a percent.
    pub rate_bp: i32,
}

impl RateSetInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            rates: self
                .rates
                .into_iter()
                .map(|rate| RateInput {
                    name: tidy_required(&rate.name),
                    ..rate
                })
                .collect(),
            ..self
        };
        Validator::default()
            .check(
                "rates",
                (1..=30).contains(&input.rates.len()),
                "Enter between 1 and 30 rates.",
            )
            .check(
                "rates",
                input.rates.iter().all(|rate| {
                    (1..=30).contains(&rate.name.chars().count())
                        && (0..=10_000).contains(&rate.rate_bp)
                }),
                "Give every tax a name and a rate between 0 and 100%.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_uses_the_last_set_that_started() {
        let rate = |from: &str, name: &str, rate_bp| TaxRate {
            valid_from: from.parse().unwrap(),
            situation: Situation::OtherRegion,
            name: name.to_owned(),
            rate_bp,
        };
        let category = TaxCategory {
            id: Uuid::nil(),
            country_code: "IN".to_owned(),
            name: "Internet".to_owned(),
            service_code: None,
            place_rule: PlaceRule::Site,
            is_active: true,
            rates: vec![
                rate("2027-04-01", "IGST", 1200),
                rate("2017-07-01", "IGST", 1800),
            ],
        };
        let on = |date: &str| -> Vec<i32> {
            category
                .rates_on(date.parse().unwrap(), Situation::OtherRegion)
                .iter()
                .map(|rate| rate.rate_bp)
                .collect()
        };
        assert_eq!(on("2027-03-31"), [1800]);
        assert_eq!(on("2027-04-01"), [1200]);
        assert!(on("2017-06-30").is_empty());
    }
}
