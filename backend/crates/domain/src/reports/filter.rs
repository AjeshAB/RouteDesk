//! Which entries a report has.

use chrono::NaiveDate;
use uuid::Uuid;

use super::ReportEntry;
use crate::shared::stored_enum;

stored_enum! {
    /// The day that decides whether an entry is in the range.
    pub enum DateBasis {
        /// Day by which it has to be paid.
        Due = "due",
        /// Day on which it was paid in full.
        Paid = "paid",
        /// Day on which its link went live.
        Activation = "activation",
        /// First day of the price or cost that it comes from.
        Commencement = "commencement",
    }
}

/// Limits a report.
#[derive(Debug, Clone)]
pub struct ReportFilter {
    /// Which day counts.
    pub basis: DateBasis,
    /// First day. Empty for the beginning.
    pub from: Option<NaiveDate>,
    /// Last day. Empty for today and everything that exists already.
    pub to: Option<NaiveDate>,
    /// Only this project. Leaves out expenses of the office.
    pub project_id: Option<Uuid>,
    /// Only links of this ISP.
    pub isp_id: Option<Uuid>,
}

impl ReportFilter {
    /// Whether an entry is in the report.
    pub fn matches(&self, entry: &ReportEntry) -> bool {
        entry.day(self.basis).is_some_and(|day| {
            self.from.is_none_or(|from| day >= from) && self.to.is_none_or(|to| day <= to)
        }) && (self.project_id.is_none() || self.project_id == entry.project_id)
            && (self.isp_id.is_none() || self.isp_id == entry.isp_id)
    }
}
