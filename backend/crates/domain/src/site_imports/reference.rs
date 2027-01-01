//! What an import is compared with.

use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    fields::RecordFields,
    isps::Isp,
    lists::{ListKey, ListOption},
    places::Country,
    projects::BillingProfile,
};

/// Everything that is known before the file is read.
#[derive(Debug, Clone)]
pub struct ImportReference {
    /// The day of the import.
    pub today: NaiveDate,
    /// Countries with their states.
    pub countries: Vec<Country>,
    /// Every choice of every list.
    pub options: Vec<ListOption>,
    /// Every ISP.
    pub isps: Vec<Isp>,
    /// Billing profiles of the project.
    pub billing_profiles: Vec<BillingProfile>,
    /// Details of locations.
    pub location_fields: RecordFields,
    /// Details of links.
    pub link_fields: RecordFields,
    /// Locations that the project has already.
    pub sites: Vec<ExistingSite>,
}

/// A location that is there already.
#[derive(Debug, Clone)]
pub struct ExistingSite {
    /// Location id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Roles of its links, except of those that are over.
    pub role_ids: Vec<Uuid>,
    /// Circuit IDs of those links.
    pub circuit_ids: Vec<String>,
}

impl ImportReference {
    /// Choices of a list that are offered for new records.
    pub(super) fn offered(&self, list: ListKey) -> impl Iterator<Item = &ListOption> {
        self.options
            .iter()
            .filter(move |option| option.list == list && option.is_active)
    }

    /// Finds an offered choice by its name.
    pub(super) fn option(&self, list: ListKey, label: &str) -> Option<&ListOption> {
        self.offered(list).find(|option| option.label == label)
    }

    /// ISPs that are offered for new links.
    pub(super) fn offered_isps(&self) -> impl Iterator<Item = &Isp> {
        self.isps.iter().filter(|isp| isp.is_active)
    }
}

/// The name of a billing profile in the sheet. Customers with a tax number in
/// several states have several profiles with the same legal name.
pub(super) fn profile_label(profile: &BillingProfile) -> String {
    match &profile.tax_number {
        Some(number) => format!("{} ({number})", profile.legal_name),
        None => profile.legal_name.clone(),
    }
}
