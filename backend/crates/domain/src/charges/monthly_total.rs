//! What charges come to per month.

use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;

use super::{Charge, ChargeSide, CycleUnit};
use crate::shared::share_of;

/// Repeating charges in one currency, as an average month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MonthlyTotal {
    /// Currency code.
    pub currency: String,
    /// What the customer pays, in hundredths (paise).
    pub price: i64,
    /// What we pay ISPs.
    pub cost: i64,
}

/// Adds up charges that repeat and have not ended, before tax. One-off charges
/// are left out.
pub fn monthly_totals(charges: &[Charge], today: NaiveDate) -> Vec<MonthlyTotal> {
    let mut totals: Vec<MonthlyTotal> = Vec::new();
    for charge in charges {
        let details = &charge.details;
        if details.ends_on.is_some_and(|end| end < today) {
            continue;
        }
        let every = i64::from(details.cycle.price_every);
        let amount = match details.cycle.unit {
            CycleUnit::Once => continue,
            CycleUnit::Month => share_of(details.net_for((1, 1)), 1, every),
            CycleUnit::Day => share_of(details.net_for((1, 1)), 365, 12 * every),
        };
        let index = totals
            .iter()
            .position(|total| total.currency == details.currency)
            .unwrap_or_else(|| {
                totals.push(MonthlyTotal {
                    currency: details.currency.clone(),
                    price: 0,
                    cost: 0,
                });
                totals.len() - 1
            });
        match details.side {
            ChargeSide::Customer => totals[index].price += amount,
            ChargeSide::Isp => totals[index].cost += amount,
        }
    }
    totals
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::charges::{ChargeInput, ChargeOwner, ChargeOwnerKind, Cycle, Timing, tests::plan};

    fn charge(details: ChargeInput) -> Charge {
        Charge {
            id: Uuid::nil(),
            owner: ChargeOwner {
                kind: ChargeOwnerKind::Link,
                id: Uuid::nil(),
            },
            type_name: String::new(),
            tax_category_name: None,
            billed_until: None,
            details,
        }
    }

    #[test]
    fn a_yearly_cost_counts_for_a_twelfth() {
        let yearly = Cycle {
            unit: CycleUnit::Month,
            price_every: 12,
            bill_every: 12,
            timing: Timing::Advance,
        };
        let once = Cycle {
            unit: CycleUnit::Once,
            ..yearly
        };
        let charges = [
            charge(plan()),
            charge(ChargeInput {
                side: ChargeSide::Isp,
                amount: 1_200_000,
                cycle: yearly,
                ..plan()
            }),
            charge(ChargeInput {
                cycle: once,
                ..plan()
            }),
            charge(ChargeInput {
                ends_on: "2027-01-31".parse().ok(),
                ..plan()
            }),
        ];
        assert_eq!(
            monthly_totals(&charges, "2027-02-01".parse().unwrap()),
            [MonthlyTotal {
                currency: "INR".to_owned(),
                price: 200_000,
                cost: 100_000,
            }]
        );
    }
}
