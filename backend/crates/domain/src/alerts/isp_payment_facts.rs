//! Turning what ISPs have to be paid into dates that people are told about.

use std::collections::BTreeMap;

use super::{AlertEvent, AlertFact, AlertTarget, AlertWords};
use crate::{
    isp_payments::{IspCost, list_dues},
    shared::{add_days, plain_amount},
    tax::TaxCategory,
};

/// How long a payment that is late is still news. Without a limit, someone who
/// enters an old cost would get an alert for every month since then.
const DAYS_LATE: i64 = 31;

/// Lists what falls due within `days_ahead` days, and what is a little late. What a
/// link has to be paid for on the same day is one piece of news.
pub fn isp_payment_facts(
    costs: &[IspCost],
    categories: &[TaxCategory],
    days_ahead: u32,
) -> Vec<AlertFact> {
    let mut facts = BTreeMap::new();
    for cost in costs {
        let until = add_days(cost.today, i64::from(days_ahead));
        for due in list_dues(std::slice::from_ref(cost), categories, cost.today, until) {
            if due.due_on < add_days(cost.today, -DAYS_LATE) {
                continue;
            }
            let owner = due.link_id.or(due.location_id).unwrap_or(due.project_id);
            let key = format!("isp_payment:{owner}:{}:{}", due.due_on, due.currency);
            let (amount, what, _) = facts
                .entry(key)
                .or_insert_with(|| (0, Vec::new(), (cost, due.due_on)));
            *amount += due.net + due.tax;
            what.push(due.description);
        }
    }
    facts
        .into_iter()
        .map(|(key, (amount, what, (cost, date)))| AlertFact {
            event: AlertEvent::IspPaymentDue,
            key,
            target: AlertTarget {
                project_id: Some(cost.project_id),
                location_id: cost.location.as_ref().map(|location| location.id),
                link_id: cost.link.as_ref().map(|link| link.id),
            },
            invoice_id: None,
            time_zone: cost.time_zone.clone(),
            today: cost.today,
            date,
            words: AlertWords {
                project: cost.project_name.clone(),
                location: cost
                    .location
                    .as_ref()
                    .map_or_else(String::new, |location| location.name.clone()),
                link: cost
                    .link
                    .as_ref()
                    .map_or_else(String::new, |link| link.code.clone()),
                isp: cost
                    .isp
                    .as_ref()
                    .map_or_else(|| "the ISP".to_owned(), |isp| isp.name.clone()),
                what: what.join(", "),
                amount: plain_amount(amount, &cost.charge.details.currency),
                ..AlertWords::default()
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isp_payments::{CostLink, test_cost};

    #[test]
    fn one_link_and_day_is_one_piece_of_news() {
        // Today is 1 February, and both started on 1 January.
        let (plan, mut address) = (test_cost(), test_cost());
        address.charge.type_name = "Static IP".to_owned();
        let facts = isp_payment_facts(&[plan, address], &[], 7);
        let days: Vec<_> = facts.iter().map(|fact| fact.date.to_string()).collect();
        assert_eq!(days, ["2027-01-01", "2027-02-01"]);
        assert_eq!(facts[1].words.amount, "INR 4000.00");
        assert_eq!(facts[1].words.what, "Internet plan, Static IP");
    }

    #[test]
    fn old_news_is_left_out() {
        let mut cost = test_cost();
        cost.charge.details.starts_on = "2026-01-01".parse().unwrap();
        cost.link = cost.link.map(|link| CostLink {
            live_on: "2026-01-01".parse().ok(),
            ..link
        });
        assert_eq!(isp_payment_facts(&[cost], &[], 7).len(), 2);
    }
}
