//! Our own legal names, addresses and tax registrations.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    places::Country,
    shared::{DomainError, Validator, tidy, tidy_required},
    users::looks_like_email,
};

/// A registration under which we send invoices.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Seller {
    /// Seller id.
    pub id: Uuid,
    /// What is printed about it, and how it numbers invoices.
    #[serde(flatten)]
    pub details: SellerInput,
}

/// What an administrator enters for a seller.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SellerInput {
    /// Name on invoices.
    pub legal_name: String,
    /// Tax number. Without one, no tax is added to invoices.
    pub tax_number: Option<String>,
    /// Street address.
    pub address: String,
    /// City.
    pub city: Option<String>,
    /// Country code.
    pub country_code: String,
    /// State code. Decides which tax applies.
    pub region_code: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// Email address on invoices.
    pub email: Option<String>,
    /// Phone number on invoices.
    pub phone: Option<String>,
    /// Bank account or UPI address.
    pub payment_details: Option<String>,
    /// Sentence for sales without tax to a special economic zone or abroad.
    pub zero_rated_note: Option<String>,
    /// Last line of every invoice.
    pub footer: Option<String>,
    /// Start of invoice numbers, such as RD in RD/26-27/00001.
    pub invoice_prefix: String,
    /// Start of credit note numbers.
    pub credit_prefix: String,
    /// Used for customers that have no other seller chosen.
    pub is_default: bool,
}

impl SellerInput {
    /// Cleans and checks the input. `country` is the chosen country, if it exists.
    pub fn checked(self, country: Option<&Country>) -> Result<Self, DomainError> {
        let input = Self {
            legal_name: tidy_required(&self.legal_name),
            tax_number: tidy(self.tax_number).map(|number| number.replace(' ', "").to_uppercase()),
            address: tidy_required(&self.address),
            city: tidy(self.city),
            region_code: tidy(self.region_code),
            postal_code: tidy(self.postal_code),
            email: tidy(self.email),
            phone: tidy(self.phone),
            payment_details: tidy(self.payment_details),
            zero_rated_note: tidy(self.zero_rated_note),
            footer: tidy(self.footer),
            invoice_prefix: tidy_required(&self.invoice_prefix).to_uppercase(),
            credit_prefix: tidy_required(&self.credit_prefix).to_uppercase(),
            ..self
        };
        let region = country.and_then(|country| country.region(input.region_code.as_deref()?));
        let prefix = region.and_then(|region| region.tax_prefix.as_deref());
        // With a year and five digits this stays within the 16 characters that
        // India allows for an invoice number.
        let is_prefix = |text: &str| {
            (1..=4).contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric())
        };
        Validator::default()
            .text("legal_name", &input.legal_name, 200)
            .text("address", &input.address, 500)
            .optional_text("city", input.city.as_ref(), 100)
            .optional_text("postal_code", input.postal_code.as_ref(), 20)
            .optional_text("phone", input.phone.as_ref(), 40)
            .optional_text("payment_details", input.payment_details.as_ref(), 500)
            .optional_text("zero_rated_note", input.zero_rated_note.as_ref(), 300)
            .optional_text("footer", input.footer.as_ref(), 300)
            .check("country_code", country.is_some(), "Choose a country.")
            .check(
                "region_code",
                match &input.region_code {
                    Some(_) => region.is_some(),
                    None => country.is_none_or(|country| country.regions.is_empty()),
                },
                "Choose a state. It decides which tax applies.",
            )
            .check(
                "tax_number",
                match (&input.tax_number, prefix) {
                    (Some(number), Some(prefix)) => number.starts_with(prefix),
                    _ => true,
                },
                "This number belongs to a different state.",
            )
            .check(
                "email",
                input.email.as_deref().is_none_or(looks_like_email),
                "Enter a valid email address.",
            )
            .check(
                "invoice_prefix",
                is_prefix(&input.invoice_prefix),
                "Use 1 to 4 letters or digits.",
            )
            .check(
                "credit_prefix",
                is_prefix(&input.credit_prefix) && input.credit_prefix != input.invoice_prefix,
                "Use 1 to 4 letters or digits, different from those for invoices.",
            )
            .finish()?;
        Ok(input)
    }
}
