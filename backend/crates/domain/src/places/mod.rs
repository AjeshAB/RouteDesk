//! Countries and their states.
//!
//! They are rows in the database, so another country can be added as data.

use serde::Serialize;
use utoipa::ToSchema;

/// A country that addresses and tax numbers can belong to.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Country {
    /// Two-letter ISO code.
    pub code: String,
    /// Name.
    pub name: String,
    /// Three-letter ISO code of its currency.
    pub currency: String,
    /// What a business's tax number is called, such as "GST number".
    pub tax_number_label: String,
    /// Regular expression for tax numbers, if they are checked.
    #[serde(skip)]
    pub tax_number_pattern: Option<String>,
    /// Time zone that decides which day it is.
    #[serde(skip)]
    pub time_zone: String,
    /// Month in which the financial year starts.
    #[serde(skip)]
    pub fiscal_year_start_month: u32,
    /// Its states, by name.
    pub regions: Vec<Region>,
}

impl Country {
    /// Finds a state by its code.
    pub fn region(&self, code: &str) -> Option<&Region> {
        self.regions.iter().find(|region| region.code == code)
    }
}

/// A state or union territory.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Region {
    /// Code, unique within the country.
    pub code: String,
    /// Name.
    pub name: String,
    /// What tax numbers issued here start with, if that is fixed.
    #[serde(skip)]
    pub tax_prefix: Option<String>,
    /// Whether it is a union territory without a legislature, for tax purposes.
    #[serde(skip)]
    pub is_territory: bool,
}
