//! Who invoices of a project are addressed to.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    charges::BillingRules,
    fields::{Details, RecordFields},
    places::Country,
    shared::{DomainError, Validator, tidy, tidy_required},
    users::{looks_like_email, normalise_email},
};

/// A legal name, address and tax number. A customer that is registered in
/// several states has one for each.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BillingProfile {
    /// Billing profile id.
    pub id: Uuid,
    /// The project it belongs to.
    pub project_id: Uuid,
    /// Name on invoices.
    pub legal_name: String,
    /// Tax number, such as a GST number.
    pub tax_number: Option<String>,
    /// Street address.
    pub address: Option<String>,
    /// City.
    pub city: Option<String>,
    /// Country code.
    pub country_code: String,
    /// State code.
    pub region_code: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// Currency of its invoices.
    pub currency: String,
    /// Where invoices are sent.
    pub invoice_emails: Vec<String>,
    /// How it is invoiced.
    pub rules: BillingRules,
    /// Optional details.
    pub details: Details,
}

/// What a person enters for a billing profile.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct BillingProfileInput {
    /// Name on invoices.
    pub legal_name: String,
    /// Tax number, such as a GST number.
    pub tax_number: Option<String>,
    /// Street address.
    pub address: Option<String>,
    /// City.
    pub city: Option<String>,
    /// Country code.
    pub country_code: String,
    /// State code.
    pub region_code: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// Currency of its invoices. Defaults to the country's.
    pub currency: Option<String>,
    /// Where invoices are sent.
    #[serde(default)]
    pub invoice_emails: Vec<String>,
    /// How it is invoiced.
    #[serde(default)]
    pub rules: BillingRules,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl BillingProfileInput {
    /// Cleans and checks the input. `country` is the chosen country, if it exists.
    ///
    /// The format of the tax number is checked by the database, which holds the
    /// pattern.
    pub fn checked(
        self,
        country: Option<&Country>,
        fields: &RecordFields,
    ) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let input = Self {
            legal_name: tidy_required(&self.legal_name),
            // People paste these with spaces and in lower case.
            tax_number: tidy(self.tax_number).map(|number| number.replace(' ', "").to_uppercase()),
            address: tidy(self.address),
            city: tidy(self.city),
            region_code: tidy(self.region_code),
            postal_code: tidy(self.postal_code),
            currency: tidy(self.currency)
                .map(|code| code.to_uppercase())
                .or_else(|| country.map(|country| country.currency.clone())),
            invoice_emails: self
                .invoice_emails
                .iter()
                .map(|email| normalise_email(email))
                .filter(|email| !email.is_empty())
                .collect(),
            details: self.details.checked(fields, &mut validator)?,
            rules: self.rules,
            country_code: self.country_code,
        };
        input.rules.check(&mut validator);
        let region = country.and_then(|country| country.region(input.region_code.as_deref()?));
        let prefix = region.and_then(|region| region.tax_prefix.as_deref());
        validator
            .text("legal_name", &input.legal_name, 200)
            .optional_text("address", input.address.as_ref(), 500)
            .optional_text("city", input.city.as_ref(), 100)
            .optional_text("postal_code", input.postal_code.as_ref(), 20)
            .optional_text("tax_number", input.tax_number.as_ref(), 30)
            .check("country_code", country.is_some(), "Choose a country.")
            .check(
                "region_code",
                input.region_code.is_none() || region.is_some(),
                "Choose a state of this country.",
            )
            // A number from another state would put the wrong tax on invoices.
            .check(
                "tax_number",
                match (&input.tax_number, prefix) {
                    (Some(number), Some(prefix)) => number.starts_with(prefix),
                    _ => true,
                },
                "This number belongs to a different state.",
            )
            .check(
                "currency",
                input.currency.as_ref().is_some_and(|code| {
                    code.len() == 3 && code.chars().all(|letter| letter.is_ascii_uppercase())
                }),
                "Use a three-letter currency code, such as INR.",
            )
            .check(
                "invoice_emails",
                input.invoice_emails.len() <= 10
                    && input
                        .invoice_emails
                        .iter()
                        .all(|email| looks_like_email(email)),
                "Enter up to 10 valid email addresses, separated by commas.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fields::RecordKind, places::Region};

    fn fields() -> RecordFields {
        RecordFields::new(RecordKind::BillingProfile, &[], &[])
    }

    fn india() -> Country {
        Country {
            code: "IN".to_owned(),
            name: "India".to_owned(),
            currency: "INR".to_owned(),
            tax_number_label: "GST number".to_owned(),
            tax_number_pattern: None,
            time_zone: "Asia/Kolkata".to_owned(),
            fiscal_year_start_month: 4,
            regions: vec![Region {
                code: "KL".to_owned(),
                name: "Kerala".to_owned(),
                tax_prefix: Some("32".to_owned()),
                is_territory: false,
            }],
        }
    }

    fn input(tax_number: &str) -> BillingProfileInput {
        BillingProfileInput {
            legal_name: "Acme Pvt Ltd".to_owned(),
            tax_number: Some(tax_number.to_owned()),
            address: None,
            city: None,
            country_code: "IN".to_owned(),
            region_code: Some("KL".to_owned()),
            postal_code: None,
            currency: None,
            invoice_emails: vec![" Bills@Acme.in ".to_owned()],
            rules: BillingRules::default(),
            details: Details::default(),
        }
    }

    #[test]
    fn tidies_input_and_takes_the_currency_of_the_country() {
        let profile = input("32aaaca 1234a1z5")
            .checked(Some(&india()), &fields())
            .unwrap();
        assert_eq!(profile.tax_number.as_deref(), Some("32AAACA1234A1Z5"));
        assert_eq!(profile.currency.as_deref(), Some("INR"));
        assert_eq!(profile.invoice_emails, ["bills@acme.in"]);
    }

    #[test]
    fn refuses_a_tax_number_of_another_state() {
        assert!(
            input("33AAACA1234A1Z5")
                .checked(Some(&india()), &fields())
                .is_err()
        );
    }
}
