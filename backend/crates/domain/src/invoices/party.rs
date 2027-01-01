//! Seller and buyer as printed on an invoice.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{places::Country, projects::BillingProfile, sellers::Seller};

/// A seller or buyer as printed. A copy, so that it stays as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Party {
    /// Legal name.
    pub name: String,
    /// Address, one line each.
    pub address: Vec<String>,
    /// What the tax number is called, such as "GST number".
    pub tax_number_label: String,
    /// Tax number.
    pub tax_number: Option<String>,
    /// State, with its code for tax purposes.
    pub region: Option<String>,
    /// Email address.
    pub email: Option<String>,
    /// Phone number.
    pub phone: Option<String>,
    /// For the seller: how to pay.
    pub payment_details: Option<String>,
    /// For the seller: last line of the page.
    pub footer: Option<String>,
}

impl Party {
    /// Copies what an invoice says about us.
    pub fn from_seller(seller: &Seller, country: &Country) -> Self {
        let details = &seller.details;
        Self {
            name: details.legal_name.clone(),
            address: address_lines(
                Some(&details.address),
                details.city.as_deref(),
                details.postal_code.as_deref(),
                country,
            ),
            tax_number_label: country.tax_number_label.clone(),
            tax_number: details.tax_number.clone(),
            region: region_label(country, details.region_code.as_deref()),
            email: details.email.clone(),
            phone: details.phone.clone(),
            payment_details: details.payment_details.clone(),
            footer: details.footer.clone(),
        }
    }

    /// Copies what an invoice says about the customer.
    pub fn from_buyer(profile: &BillingProfile, country: &Country) -> Self {
        Self {
            name: profile.legal_name.clone(),
            address: address_lines(
                profile.address.as_ref(),
                profile.city.as_deref(),
                profile.postal_code.as_deref(),
                country,
            ),
            tax_number_label: country.tax_number_label.clone(),
            tax_number: profile.tax_number.clone(),
            region: region_label(country, profile.region_code.as_deref()),
            email: profile.invoice_emails.first().cloned(),
            phone: None,
            payment_details: None,
            footer: None,
        }
    }
}

/// Name of a state, with the number that tax offices use for it.
pub(super) fn region_label(country: &Country, code: Option<&str>) -> Option<String> {
    let region = country.region(code?)?;
    Some(match &region.tax_prefix {
        Some(prefix) => format!("{} ({prefix})", region.name),
        None => region.name.clone(),
    })
}

fn address_lines(
    address: Option<&String>,
    city: Option<&str>,
    postal_code: Option<&str>,
    country: &Country,
) -> Vec<String> {
    let town: Vec<&str> = [city, postal_code].into_iter().flatten().collect();
    address
        .into_iter()
        .flat_map(|text| text.lines())
        .map(str::to_owned)
        .chain((!town.is_empty()).then(|| town.join(" ")))
        .chain([country.name.clone()])
        .filter(|line| !line.trim().is_empty())
        .collect()
}
