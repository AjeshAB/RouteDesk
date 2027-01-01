//! A charge together with everything that decides how it is invoiced.

use chrono::{Datelike, NaiveDate};
use uuid::Uuid;

use super::{BillingRules, Charge, CycleUnit, Period, free_ranges, periods};
use crate::tax::PlaceOfSupply;

/// A customer's charge, seen from the invoice.
#[derive(Debug, Clone)]
pub struct BillableCharge {
    /// The charge.
    pub charge: Charge,
    /// Billing profile of its location, or the project's default one.
    pub billing_profile_id: Option<Uuid>,
    /// Location, unless it is for the whole project.
    pub site: Option<BillableSite>,
    /// Link, if it is for one.
    pub link: Option<BillableLink>,
    /// First and last days of what was invoiced already, in order.
    pub taken: Vec<(NaiveDate, NaiveDate)>,
}

/// The location a charge is for.
#[derive(Debug, Clone)]
pub struct BillableSite {
    /// Location id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Where it is, for tax purposes.
    pub place: PlaceOfSupply,
}

/// The link a charge is for.
#[derive(Debug, Clone)]
pub struct BillableLink {
    /// Link id.
    pub id: Uuid,
    /// ISP and code, such as "Jio K-0001".
    pub name: String,
    /// Day it started to work.
    pub live_on: Option<NaiveDate>,
    /// Day it ended.
    pub terminated_on: Option<NaiveDate>,
}

impl BillableCharge {
    /// Lists what can be invoiced by `until` and was not yet.
    ///
    /// Repeating charges of a link run only while it works: nobody pays a
    /// monthly fee for a link that is still being installed, or after its end.
    pub fn open_periods(&self, rules: &BillingRules, until: NaiveDate) -> Vec<Period> {
        let details = &self.charge.details;
        if details.cycle.unit == CycleUnit::Once {
            if !self.taken.is_empty() {
                return Vec::new();
            }
            return periods(
                details.cycle,
                details.starts_on,
                None,
                1,
                rules.part_period,
                until,
            );
        }
        let mut first = details.starts_on;
        let mut last = details.ends_on;
        if let Some(link) = &self.link {
            let Some(live_on) = link.live_on else {
                return Vec::new();
            };
            first = first.max(live_on);
            if let Some(end) = link.terminated_on {
                last = Some(last.map_or(end, |last| last.min(end)));
            }
        }
        // Once something is invoiced, that fixes where the periods began.
        if let Some((start, _)) = self.taken.first() {
            first = *start;
        }
        let anchor = rules
            .invoice_day
            .and_then(|day| u32::try_from(day).ok())
            .unwrap_or_else(|| details.starts_on.max(first).day());
        free_ranges(first, &self.taken)
            .into_iter()
            .flat_map(|(start, gap_end)| {
                let end = match (gap_end, last) {
                    (Some(gap), Some(last)) => Some(gap.min(last)),
                    (gap, last) => gap.or(last),
                };
                periods(details.cycle, start, end, anchor, rules.part_period, until)
            })
            .collect()
    }
}
