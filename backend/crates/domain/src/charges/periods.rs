//! Cutting time into the periods that are invoiced.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::PartPeriod;
use crate::shared::{add_days, month_day, stored_enum};

stored_enum! {
    /// What a cycle counts in.
    pub enum CycleUnit {
        /// Charged a single time.
        Once = "once",
        /// Days.
        Day = "day",
        /// Calendar months.
        Month = "month",
    }
}

stored_enum! {
    /// When a period is invoiced.
    pub enum Timing {
        /// At its start.
        Advance = "advance",
        /// After its end.
        Arrears = "arrears",
    }
}

/// How often a charge repeats: a price per month that is invoiced every three
/// months has `price_every` 1 and `bill_every` 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Cycle {
    /// What the numbers below count.
    pub unit: CycleUnit,
    /// The amount is for this many units.
    pub price_every: i32,
    /// It is invoiced after this many units. A multiple of `price_every`.
    pub bill_every: i32,
    /// When a period is invoiced.
    pub timing: Timing,
}

/// A stretch of time on an invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    /// First day.
    pub start: NaiveDate,
    /// Last day.
    pub end: NaiveDate,
    /// How often the amount is charged, as a fraction.
    pub times: (i64, i64),
    /// Day on which it can be invoiced.
    pub bill_on: NaiveDate,
}

/// Periods that one call returns at most. Ten years of daily invoices.
const MAX_PERIODS: usize = 3660;

/// Lists the periods from `start` that can be invoiced by `until`.
///
/// `anchor_day` is the day of the month on which periods start. If `start` is
/// another day, a part period leads up to it. `end` is the last day to charge
/// for, if there is one.
pub fn periods(
    cycle: Cycle,
    start: NaiveDate,
    end: Option<NaiveDate>,
    anchor_day: u32,
    part_period: PartPeriod,
    until: NaiveDate,
) -> Vec<Period> {
    if cycle.unit == CycleUnit::Once {
        let period = Period {
            start,
            end: start,
            times: (1, 1),
            bill_on: start,
        };
        return if start <= until { vec![period] } else { vec![] };
    }

    let mut found = Vec::new();
    let mut from = start;
    while found.len() < MAX_PERIODS && end.is_none_or(|end| from <= end) {
        let is_aligned = cycle.unit == CycleUnit::Day || month_day(from, 0, anchor_day) == from;
        // The start of each price unit, and how many there are in this period.
        let (base, units) = if is_aligned {
            (
                from,
                i64::from(cycle.bill_every / cycle.price_every.max(1)).max(1),
            )
        } else {
            let this_month = month_day(from, 0, anchor_day);
            let next = if this_month > from {
                this_month
            } else {
                month_day(from, 1, anchor_day)
            };
            (month_day(next, -cycle.price_every, anchor_day), 1)
        };
        let unit_start = |index: i64| {
            let count = i64::from(cycle.price_every) * index;
            match cycle.unit {
                CycleUnit::Day => add_days(base, count),
                _ => month_day(base, i32::try_from(count).unwrap_or(0), anchor_day),
            }
        };
        let next = unit_start(units);
        let full_end = add_days(next, -1);
        let last = end.map_or(full_end, |end| end.min(full_end));
        let bill_on = match cycle.timing {
            Timing::Advance => from,
            Timing::Arrears => next.min(add_days(last, 1)),
        };
        if bill_on > until {
            break;
        }
        let times = times_used((from, last), units, unit_start, part_period);
        if times.0 > 0 {
            found.push(Period {
                start: from,
                end: last,
                times,
                bill_on,
            });
        }
        from = next;
    }
    found
}

/// How many price units the days from `first` to `last` come to.
fn times_used(
    (first, last): (NaiveDate, NaiveDate),
    units: i64,
    unit_start: impl Fn(i64) -> NaiveDate,
    part_period: PartPeriod,
) -> (i64, i64) {
    let (mut whole, mut part) = (0, (0, 1));
    for index in 0..units {
        let (begin, finish) = (unit_start(index), add_days(unit_start(index + 1), -1));
        let used = (last.min(finish) - first.max(begin)).num_days() + 1;
        let length = (finish - begin).num_days() + 1;
        if used >= length {
            whole += 1;
        } else if used > 0 {
            part = (used, length);
        }
    }
    match part_period {
        PartPeriod::ByDay => (whole * part.1 + part.0, part.1),
        PartPeriod::Full => (whole + i64::from(part.0 > 0), 1),
        PartPeriod::Free => (whole, 1),
    }
}

/// The stretches from `start` that `taken` leaves open, each with its last day.
/// The final one has no end. `taken` holds first and last days, in order.
pub fn free_ranges(
    start: NaiveDate,
    taken: &[(NaiveDate, NaiveDate)],
) -> Vec<(NaiveDate, Option<NaiveDate>)> {
    let mut ranges = Vec::new();
    let mut from = start;
    for (first, last) in taken {
        if *first > from {
            ranges.push((from, Some(add_days(*first, -1))));
        }
        from = from.max(add_days(*last, 1));
    }
    ranges.push((from, None));
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn months(price_every: i32, bill_every: i32, timing: Timing) -> Cycle {
        Cycle {
            unit: CycleUnit::Month,
            price_every,
            bill_every,
            timing,
        }
    }

    /// Start, end and multiplier of each period.
    fn list(
        cycle: Cycle,
        (start, end): (&str, Option<&str>),
        anchor: u32,
        part: PartPeriod,
        until: &str,
    ) -> Vec<(String, String, (i64, i64))> {
        periods(cycle, day(start), end.map(day), anchor, part, day(until))
            .into_iter()
            .map(|period| {
                (
                    period.start.to_string(),
                    period.end.to_string(),
                    period.times,
                )
            })
            .collect()
    }

    fn row(start: &str, end: &str, times: (i64, i64)) -> (String, String, (i64, i64)) {
        (start.to_owned(), end.to_owned(), times)
    }

    #[test]
    fn a_monthly_price_can_be_invoiced_every_three_months() {
        let cycle = months(1, 3, Timing::Advance);
        assert_eq!(
            list(
                cycle,
                ("2027-01-01", None),
                1,
                PartPeriod::ByDay,
                "2027-04-01"
            ),
            [
                row("2027-01-01", "2027-03-31", (3, 1)),
                row("2027-04-01", "2027-06-30", (3, 1)),
            ]
        );
    }

    #[test]
    fn the_31st_comes_back_after_a_short_month() {
        let cycle = months(1, 1, Timing::Advance);
        assert_eq!(
            list(
                cycle,
                ("2027-01-31", None),
                31,
                PartPeriod::ByDay,
                "2027-03-31"
            ),
            [
                row("2027-01-31", "2027-02-27", (1, 1)),
                row("2027-02-28", "2027-03-30", (1, 1)),
                row("2027-03-31", "2027-04-29", (1, 1)),
            ]
        );
    }

    #[test]
    fn a_part_period_leads_up_to_a_fixed_invoice_day() {
        let cycle = months(1, 1, Timing::Advance);
        let run = |part| list(cycle, ("2027-01-17", None), 1, part, "2027-02-01");
        let february = row("2027-02-01", "2027-02-28", (1, 1));
        assert_eq!(
            run(PartPeriod::ByDay),
            [row("2027-01-17", "2027-01-31", (15, 31)), february.clone()]
        );
        assert_eq!(
            run(PartPeriod::Full),
            [row("2027-01-17", "2027-01-31", (1, 1)), february.clone()]
        );
        assert_eq!(run(PartPeriod::Free), [february]);
    }

    #[test]
    fn an_end_date_cuts_the_last_period_short() {
        let cycle = months(1, 3, Timing::Advance);
        // One whole month and 10 of the 28 days of February.
        assert_eq!(
            list(
                cycle,
                ("2027-01-01", Some("2027-02-10")),
                1,
                PartPeriod::ByDay,
                "2028-01-01"
            ),
            [row("2027-01-01", "2027-02-10", (38, 28))]
        );
    }

    #[test]
    fn use_is_invoiced_when_it_is_over() {
        let cycle = months(1, 1, Timing::Arrears);
        let run = |until| list(cycle, ("2027-01-01", None), 1, PartPeriod::ByDay, until);
        assert!(run("2027-01-31").is_empty());
        assert_eq!(run("2027-02-01").len(), 1);
    }

    #[test]
    fn any_number_of_days_and_single_charges_work() {
        let days = Cycle {
            unit: CycleUnit::Day,
            price_every: 10,
            bill_every: 10,
            timing: Timing::Advance,
        };
        assert_eq!(
            list(
                days,
                ("2027-01-05", None),
                5,
                PartPeriod::ByDay,
                "2027-01-15"
            ),
            [
                row("2027-01-05", "2027-01-14", (1, 1)),
                row("2027-01-15", "2027-01-24", (1, 1)),
            ]
        );
        let once = Cycle {
            unit: CycleUnit::Once,
            ..days
        };
        let run = |until| list(once, ("2027-01-05", None), 5, PartPeriod::ByDay, until);
        assert!(run("2027-01-04").is_empty());
        assert_eq!(run("2030-01-04"), [row("2027-01-05", "2027-01-05", (1, 1))]);
    }

    #[test]
    fn finds_what_was_not_invoiced_yet() {
        let taken = [
            (day("2027-01-01"), day("2027-01-31")),
            (day("2027-03-01"), day("2027-03-31")),
        ];
        assert_eq!(
            free_ranges(day("2027-01-01"), &taken),
            [
                (day("2027-02-01"), Some(day("2027-02-28"))),
                (day("2027-04-01"), None),
            ]
        );
    }
}
