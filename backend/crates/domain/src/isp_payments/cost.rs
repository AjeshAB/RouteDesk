//! An ISP charge together with everything that decides when it is due.

use chrono::{Datelike, NaiveDate};
use uuid::Uuid;

use crate::{
    charges::{Charge, CycleUnit, PartPeriod, Period, free_ranges, periods},
    shared::month_day,
};

/// Something that an ISP has to be paid for.
#[derive(Debug, Clone)]
pub struct IspCost {
    /// The charge.
    pub charge: Charge,
    /// Project it belongs to.
    pub project_id: Uuid,
    /// Name of the project.
    pub project_name: String,
    /// Time zone of its place, which decides what day it is there.
    pub time_zone: String,
    /// Today's date there.
    pub today: NaiveDate,
    /// Location, unless it is for the whole project.
    pub location: Option<CostLocation>,
    /// Link, if it is for one.
    pub link: Option<CostLink>,
    /// Who is paid. Only known for links.
    pub isp: Option<CostIsp>,
    /// First and last days of what was settled already, in order.
    pub taken: Vec<(NaiveDate, NaiveDate)>,
}

/// The location that a cost is for.
#[derive(Debug, Clone)]
pub struct CostLocation {
    /// Location id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
}

/// The link that a cost is for.
#[derive(Debug, Clone)]
pub struct CostLink {
    /// Link id.
    pub id: Uuid,
    /// Its code.
    pub code: String,
    /// Day it started to work.
    pub live_on: Option<NaiveDate>,
    /// Day it ended.
    pub terminated_on: Option<NaiveDate>,
}

/// The ISP that is paid.
#[derive(Debug, Clone)]
pub struct CostIsp {
    /// ISP id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
}

impl IspCost {
    /// Lists what falls due by `until` and was not settled yet.
    ///
    /// Many ISPs want the first period in advance. So it is due from the first day
    /// of the charge, even if the link does not work yet. Later periods wait until
    /// it is live, and nothing is due after its end.
    pub fn open_periods(&self, until: NaiveDate) -> Vec<Period> {
        let details = &self.charge.details;
        if details.cycle.unit == CycleUnit::Once {
            if !self.taken.is_empty() {
                return Vec::new();
            }
            let day = details.starts_on.day();
            return periods(
                details.cycle,
                details.starts_on,
                None,
                day,
                PartPeriod::ByDay,
                until,
            );
        }
        let mut first = details.starts_on;
        let mut last = details.ends_on;
        let mut is_waiting = false;
        if let Some(link) = &self.link {
            is_waiting = link.live_on.is_none();
            first = link.live_on.map_or(first, |live_on| first.max(live_on));
            if let Some(end) = link.terminated_on {
                last = Some(last.map_or(end, |last| last.min(end)));
            }
        }
        if is_waiting && !self.taken.is_empty() {
            return Vec::new();
        }
        // A first period that was paid before the link went live says where the
        // following ones start.
        if let Some((start, _)) = self.taken.first() {
            first = first.min(*start);
        }
        let usual_day = details.starts_on.max(first).day();
        let mut found: Vec<_> = free_ranges(first, &self.taken)
            .into_iter()
            .flat_map(|(start, gap_end)| {
                let end = match (gap_end, last) {
                    (Some(gap), Some(last)) => Some(gap.min(last)),
                    (gap, last) => gap.or(last),
                };
                // The bill of an ISP can start on another day than expected. What
                // follows it then goes on from there.
                let is_usual = month_day(start, 0, usual_day) == start;
                let day = if is_usual { usual_day } else { start.day() };
                periods(details.cycle, start, end, day, PartPeriod::ByDay, until)
            })
            .collect();
        if is_waiting {
            found.truncate(1);
        }
        found
    }

    /// The only day of a charge that is paid once.
    pub fn single_day(&self) -> Option<NaiveDate> {
        let details = &self.charge.details;
        (details.cycle.unit == CycleUnit::Once).then_some(details.starts_on)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::charges::{ChargeInput, ChargeOwner, ChargeOwnerKind, ChargeSide, tests::plan};

    pub(crate) fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    /// ₹2,000 a month since January, paid every month, for a link that is live.
    pub(crate) fn monthly() -> IspCost {
        let mut details = ChargeInput {
            side: ChargeSide::Isp,
            tax_category_id: None,
            ..plan()
        };
        details.cycle.bill_every = 1;
        IspCost {
            charge: Charge {
                id: Uuid::nil(),
                owner: ChargeOwner {
                    kind: ChargeOwnerKind::Link,
                    id: Uuid::nil(),
                },
                type_name: "Internet plan".to_owned(),
                tax_category_name: None,
                billed_until: None,
                details,
            },
            project_id: Uuid::nil(),
            project_name: "Acme".to_owned(),
            time_zone: "Asia/Kolkata".to_owned(),
            today: day("2027-02-01"),
            location: None,
            link: Some(CostLink {
                id: Uuid::nil(),
                code: "K-0001".to_owned(),
                live_on: Some(day("2027-01-01")),
                terminated_on: None,
            }),
            isp: None,
            taken: Vec::new(),
        }
    }

    fn starts(cost: &IspCost, until: &str) -> Vec<String> {
        cost.open_periods(day(until))
            .iter()
            .map(|period| period.start.to_string())
            .collect()
    }

    #[test]
    fn only_the_first_period_is_due_before_a_link_is_live() {
        let mut cost = monthly();
        cost.link.as_mut().unwrap().live_on = None;
        assert_eq!(starts(&cost, "2027-06-01"), ["2027-01-01"]);
        cost.taken = vec![(day("2027-01-01"), day("2027-01-31"))];
        assert!(starts(&cost, "2027-06-01").is_empty());
        cost.link.as_mut().unwrap().live_on = Some(day("2027-01-20"));
        assert_eq!(starts(&cost, "2027-02-01"), ["2027-02-01"]);
    }

    #[test]
    fn a_month_that_was_skipped_stays_due() {
        let mut cost = monthly();
        cost.taken = vec![(day("2027-02-01"), day("2027-02-28"))];
        assert_eq!(starts(&cost, "2027-03-01"), ["2027-01-01", "2027-03-01"]);
    }

    #[test]
    fn later_periods_follow_the_days_on_the_bill() {
        let mut cost = monthly();
        cost.taken = vec![(day("2027-01-01"), day("2027-02-09"))];
        assert_eq!(starts(&cost, "2027-03-10"), ["2027-02-10", "2027-03-10"]);
    }

    #[test]
    fn nothing_is_due_after_the_end_of_a_link() {
        let mut cost = monthly();
        cost.link.as_mut().unwrap().terminated_on = Some(day("2027-02-14"));
        let open = cost.open_periods(day("2027-12-31"));
        assert_eq!(open.len(), 2);
        assert_eq!((open[1].end, open[1].times), (day("2027-02-14"), (14, 28)));
    }

    #[test]
    fn a_single_charge_is_due_once() {
        let mut cost = monthly();
        cost.charge.details.cycle.unit = CycleUnit::Once;
        assert_eq!(starts(&cost, "2027-12-31"), ["2027-01-01"]);
        cost.taken = vec![(day("2027-01-01"), day("2027-01-01"))];
        assert!(starts(&cost, "2027-12-31").is_empty());
    }
}
