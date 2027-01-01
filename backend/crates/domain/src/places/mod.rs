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
    /// Its states, by name.
    pub regions: Vec<Region>,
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
}
