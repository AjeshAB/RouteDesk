//! Adding entries up.

use std::collections::BTreeMap;

use serde::Serialize;
use utoipa::ToSchema;

use super::{DateBasis, EntryKind, ReportEntry};
use crate::shared::stored_enum;

stored_enum! {
    /// What a report is added up by.
    pub enum ReportGrouping {
        /// By customer.
        Project = "project",
        /// By site.
        Location = "location",
        /// By internet provider.
        Isp = "isp",
        /// By calendar month.
        Month = "month",
    }
}

/// Income and costs before tax in one currency, in hundredths (paise).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReportSums {
    /// Currency code.
    pub currency: String,
    /// Invoices less credit notes.
    pub income: i64,
    /// What ISPs cost, less refunds.
    pub isp_costs: i64,
    /// Expenses of locations and the office.
    pub expenses: i64,
    /// Income less all costs.
    pub margin: i64,
}

/// The sums of one project, location, ISP or month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReportGroup {
    /// The same for every report: an id or a month such as "2027-01". Empty for
    /// entries that belong to none.
    pub key: String,
    /// What it is called.
    pub label: String,
    /// Its project, for a location.
    pub context: Option<String>,
    /// Its sums.
    #[serde(flatten)]
    pub sums: ReportSums,
}

impl ReportSums {
    fn add(&mut self, entry: &ReportEntry) {
        match entry.kind {
            EntryKind::Invoice | EntryKind::CreditNote => self.income += entry.net,
            EntryKind::IspPayment | EntryKind::IspDue | EntryKind::IspRefund => {
                self.isp_costs += entry.net;
            }
            EntryKind::LocationExpense | EntryKind::OfficeExpense => self.expenses += entry.net,
        }
        self.margin = self.income - self.isp_costs - self.expenses;
    }
}

/// Adds up everything, once for each currency.
pub fn total_sums(entries: &[ReportEntry]) -> Vec<ReportSums> {
    let mut totals: BTreeMap<&str, ReportSums> = BTreeMap::new();
    for entry in entries {
        totals
            .entry(&entry.currency)
            .or_insert_with(|| ReportSums {
                currency: entry.currency.clone(),
                ..ReportSums::default()
            })
            .add(entry);
    }
    totals.into_values().collect()
}

/// Adds up each group, once for each currency. Sorted by name, and what belongs to
/// no group comes last.
pub fn group_entries(
    entries: &[ReportEntry],
    grouping: ReportGrouping,
    basis: DateBasis,
) -> Vec<ReportGroup> {
    let mut groups: BTreeMap<(String, &str), ReportGroup> = BTreeMap::new();
    for entry in entries {
        let (key, label, context) = group_of(entry, grouping, basis);
        groups
            .entry((key.clone(), entry.currency.as_str()))
            .or_insert_with(|| ReportGroup {
                key,
                label,
                context,
                sums: ReportSums {
                    currency: entry.currency.clone(),
                    ..ReportSums::default()
                },
            })
            .sums
            .add(entry);
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    if grouping != ReportGrouping::Month {
        groups.sort_by_key(|group| {
            (
                group.key.is_empty(),
                group.label.to_lowercase(),
                group.context.clone(),
                group.key.clone(),
            )
        });
    }
    groups
}

/// Key, name and context of the group that an entry belongs to.
fn group_of(
    entry: &ReportEntry,
    grouping: ReportGrouping,
    basis: DateBasis,
) -> (String, String, Option<String>) {
    let (id, name, context, other) = match grouping {
        ReportGrouping::Month => {
            let day = entry.day(basis).unwrap_or(entry.due_on);
            let label = day.format("%B %Y").to_string();
            return (day.format("%Y-%m").to_string(), label, None);
        }
        ReportGrouping::Project => (entry.project_id, &entry.project_name, None, "Our office"),
        ReportGrouping::Location => (
            entry.location_id,
            &entry.location_name,
            entry.project_name.clone(),
            "No location",
        ),
        ReportGrouping::Isp => (entry.isp_id, &entry.isp_name, None, "No ISP"),
    };
    match (id, name) {
        (Some(id), Some(name)) => (id.to_string(), name.clone(), context),
        _ => (String::new(), other.to_owned(), None),
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn entry(kind: EntryKind, project: Option<u128>, due_on: &str, net: i64) -> ReportEntry {
        ReportEntry {
            kind,
            record_id: None,
            number: None,
            description: String::new(),
            project_id: project.map(Uuid::from_u128),
            project_name: project.map(|number| format!("Project {number}")),
            location_id: None,
            location_name: None,
            link_code: None,
            isp_id: None,
            isp_name: None,
            due_on: due_on.parse().unwrap(),
            paid_on: None,
            activated_on: None,
            commenced_on: None,
            currency: "INR".to_owned(),
            net,
            tax: 0,
        }
    }

    fn entries() -> Vec<ReportEntry> {
        vec![
            entry(EntryKind::OfficeExpense, None, "2027-01-05", 50),
            entry(EntryKind::Invoice, Some(2), "2027-02-01", 1000),
            entry(EntryKind::CreditNote, Some(2), "2027-02-03", -100),
            entry(EntryKind::IspPayment, Some(2), "2027-01-31", 600),
            entry(EntryKind::IspRefund, Some(2), "2027-02-20", -60),
            entry(EntryKind::LocationExpense, Some(1), "2027-02-20", 30),
        ]
    }

    #[test]
    fn margin_is_income_less_all_costs() {
        let totals = total_sums(&entries());
        assert_eq!(
            totals,
            [ReportSums {
                currency: "INR".to_owned(),
                income: 900,
                isp_costs: 540,
                expenses: 80,
                margin: 280,
            }]
        );
    }

    #[test]
    fn the_office_comes_after_the_projects() {
        let groups = group_entries(&entries(), ReportGrouping::Project, DateBasis::Due);
        let rows: Vec<_> = groups
            .iter()
            .map(|group| (group.label.as_str(), group.sums.margin))
            .collect();
        assert_eq!(
            rows,
            [("Project 1", -30), ("Project 2", 360), ("Our office", -50)]
        );
    }

    #[test]
    fn months_are_in_order() {
        let groups = group_entries(&entries(), ReportGrouping::Month, DateBasis::Due);
        let labels: Vec<_> = groups.iter().map(|group| group.label.as_str()).collect();
        assert_eq!(labels, ["January 2027", "February 2027"]);
    }
}
