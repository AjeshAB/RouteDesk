//! Working out what has to be paid.
//!
//! Nothing is stored here, so a changed cost or a rejected payment shows at once.

use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::IspCost;
use crate::{
    charges::Timing,
    shared::{add_days, percent_of},
    tax::{Situation, TaxCategory},
};

/// A period of a charge that an ISP was not paid for yet.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IspDue {
    /// The charge.
    pub charge_id: Uuid,
    /// Who is paid. Empty for costs of a whole location or project.
    pub isp_id: Option<Uuid>,
    /// Name of who is paid.
    pub isp_name: Option<String>,
    /// Project it is for.
    pub project_id: Uuid,
    /// Name of the project.
    pub project_name: String,
    /// Location it is for.
    pub location_id: Option<Uuid>,
    /// Name of the location.
    pub location_name: Option<String>,
    /// Link it is for.
    pub link_id: Option<Uuid>,
    /// Code of the link.
    pub link_code: Option<String>,
    /// Day on which the link went live.
    pub live_on: Option<NaiveDate>,
    /// First day of the charge.
    pub starts_on: NaiveDate,
    /// What it is for, from the list of charge types.
    pub type_id: Uuid,
    /// What it is for, in words.
    pub description: String,
    /// First day that is paid for.
    pub period_start: NaiveDate,
    /// Last day that is paid for.
    pub period_end: NaiveDate,
    /// Day by which to pay.
    pub due_on: NaiveDate,
    /// Whether that day has passed.
    pub is_overdue: bool,
    /// Whether nothing was ever paid for this charge.
    pub is_first: bool,
    /// Currency code.
    pub currency: String,
    /// Expected amount before tax, in hundredths (paise).
    pub net: i64,
    /// Expected tax.
    pub tax: i64,
}

/// What is due in one currency, with tax.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct IspDueTotal {
    /// Currency code.
    pub currency: String,
    /// Amount that should have been paid already, in hundredths (paise).
    pub overdue: i64,
    /// Number of periods that it is for.
    pub overdue_count: i64,
    /// Amount that falls due from today on.
    pub coming: i64,
    /// Number of periods that it is for.
    pub coming_count: i64,
}

/// The day by which a period has to be paid.
pub fn due_day(timing: Timing, start: NaiveDate, end: NaiveDate) -> NaiveDate {
    match timing {
        Timing::Advance => start,
        Timing::Arrears => add_days(end, 1),
    }
}

/// Lists what falls due by `until`, the earliest first.
pub fn list_dues(
    costs: &[IspCost],
    categories: &[TaxCategory],
    today: NaiveDate,
    until: NaiveDate,
) -> Vec<IspDue> {
    let mut dues: Vec<IspDue> = costs
        .iter()
        .flat_map(|cost| dues_of(cost, categories, today, until))
        .collect();
    // Keeps the order of the costs for the same day.
    dues.sort_by_key(|due| due.due_on);
    dues
}

fn dues_of(
    cost: &IspCost,
    categories: &[TaxCategory],
    today: NaiveDate,
    until: NaiveDate,
) -> Vec<IspDue> {
    let details = &cost.charge.details;
    let category = categories
        .iter()
        .find(|category| Some(category.id) == details.tax_category_id);
    cost.open_periods(until)
        .into_iter()
        .enumerate()
        .map(|(index, period)| {
            let net = details.net_for(period.times);
            IspDue {
                charge_id: cost.charge.id,
                isp_id: cost.isp.as_ref().map(|isp| isp.id),
                isp_name: cost.isp.as_ref().map(|isp| isp.name.clone()),
                project_id: cost.project_id,
                project_name: cost.project_name.clone(),
                location_id: cost.location.as_ref().map(|location| location.id),
                location_name: cost.location.as_ref().map(|place| place.name.clone()),
                link_id: cost.link.as_ref().map(|link| link.id),
                link_code: cost.link.as_ref().map(|link| link.code.clone()),
                live_on: cost.link.as_ref().and_then(|link| link.live_on),
                starts_on: details.starts_on,
                type_id: details.type_id,
                description: details
                    .description
                    .clone()
                    .unwrap_or_else(|| cost.charge.type_name.clone()),
                period_start: period.start,
                period_end: period.end,
                due_on: period.bill_on,
                is_overdue: period.bill_on < today,
                is_first: index == 0 && cost.taken.is_empty(),
                currency: details.currency.clone(),
                net,
                tax: expected_tax(category, period.bill_on, net),
            }
        })
        .collect()
}

/// The tax that the ISP will probably add. Within a state and across states it
/// comes to the same in India, so the state of the ISP's office does not matter.
fn expected_tax(category: Option<&TaxCategory>, date: NaiveDate, net: i64) -> i64 {
    category.map_or(0, |category| {
        category
            .rates_on(date, Situation::SameRegion)
            .iter()
            .map(|rate| percent_of(net, rate.rate_bp))
            .sum()
    })
}

/// Adds up dues for each currency.
pub fn due_totals(dues: &[IspDue]) -> Vec<IspDueTotal> {
    let mut totals: Vec<IspDueTotal> = Vec::new();
    for due in dues {
        let index = totals
            .iter()
            .position(|total| total.currency == due.currency)
            .unwrap_or_else(|| {
                totals.push(IspDueTotal {
                    currency: due.currency.clone(),
                    overdue: 0,
                    overdue_count: 0,
                    coming: 0,
                    coming_count: 0,
                });
                totals.len() - 1
            });
        let (total, amount) = (&mut totals[index], due.net + due.tax);
        if due.is_overdue {
            total.overdue += amount;
            total.overdue_count += 1;
        } else {
            total.coming += amount;
            total.coming_count += 1;
        }
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        isp_payments::cost::tests::{day, monthly},
        tax::{PlaceRule, TaxRate},
    };

    #[test]
    fn adds_the_tax_of_the_category_and_tells_late_from_coming() {
        let rate = |name: &str| TaxRate {
            valid_from: day("2017-07-01"),
            situation: Situation::SameRegion,
            name: name.to_owned(),
            rate_bp: 900,
        };
        let category = TaxCategory {
            id: Uuid::nil(),
            country_code: "IN".to_owned(),
            name: "Internet service".to_owned(),
            service_code: None,
            place_rule: PlaceRule::Site,
            is_active: true,
            rates: vec![rate("CGST"), rate("SGST")],
        };
        let mut cost = monthly();
        cost.charge.details.tax_category_id = Some(Uuid::nil());
        let dues = list_dues(&[cost], &[category], day("2027-02-01"), day("2027-03-01"));
        let first = &dues[0];
        assert_eq!((first.net, first.tax), (200_000, 36_000));
        assert!(first.is_first && first.is_overdue);
        assert!(!dues[1].is_first && !dues[1].is_overdue);
        assert_eq!(
            due_totals(&dues),
            [IspDueTotal {
                currency: "INR".to_owned(),
                overdue: 236_000,
                overdue_count: 1,
                coming: 472_000,
                coming_count: 2,
            }]
        );
    }

    #[test]
    fn what_is_paid_afterwards_is_due_the_day_after() {
        let (start, end) = (day("2027-01-01"), day("2027-01-31"));
        assert_eq!(due_day(Timing::Advance, start, end), start);
        assert_eq!(due_day(Timing::Arrears, start, end), day("2027-02-01"));
    }
}
