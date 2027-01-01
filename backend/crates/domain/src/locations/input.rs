//! What a person enters for a location.

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::LocationStatus;
use crate::{
    fields::{Details, RecordFields},
    places::Country,
    shared::{DomainError, Validator, tidy, tidy_required},
};

/// A new location and the project it belongs to, which never changes.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewLocation {
    /// The project.
    pub project_id: Uuid,
    /// Its details.
    pub location: LocationInput,
}

/// Details of a location. Only the name is required.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LocationInput {
    /// Name, unique within the project.
    pub name: String,
    /// Who its invoices are addressed to.
    pub billing_profile_id: Option<Uuid>,
    /// Kind of site, from the list of location types.
    pub type_id: Option<Uuid>,
    /// What is sold there, from the list of products.
    pub product_id: Option<Uuid>,
    /// Where it stands.
    pub status: LocationStatus,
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
    /// Position on the map, in degrees north.
    pub latitude: Option<f64>,
    /// Position on the map, in degrees east.
    pub longitude: Option<f64>,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl LocationInput {
    /// Cleans and checks the input. `country` is the chosen country, if it exists.
    pub fn checked(
        self,
        country: Option<&Country>,
        fields: &RecordFields,
    ) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let input = Self {
            name: tidy_required(&self.name),
            address: tidy(self.address),
            city: tidy(self.city),
            region_code: tidy(self.region_code),
            postal_code: tidy(self.postal_code),
            details: self.details.checked(fields, &mut validator)?,
            ..self
        };
        let knows_region = |code: &String| {
            country.is_some_and(|country| country.regions.iter().any(|region| region.code == *code))
        };
        validator
            .text("name", &input.name, 120)
            .optional_text("address", input.address.as_ref(), 500)
            .optional_text("city", input.city.as_ref(), 100)
            .optional_text("postal_code", input.postal_code.as_ref(), 20)
            .check("country_code", country.is_some(), "Choose a country.")
            .check(
                "region_code",
                input.region_code.as_ref().is_none_or(knows_region),
                "Choose a state of this country.",
            )
            .check(
                "latitude",
                input
                    .latitude
                    .is_none_or(|value| (-90.0..=90.0).contains(&value)),
                "Use a number from -90 to 90.",
            )
            .check(
                "longitude",
                input
                    .longitude
                    .is_none_or(|value| (-180.0..=180.0).contains(&value)),
                "Use a number from -180 to 180.",
            )
            .check(
                "longitude",
                input.latitude.is_some() == input.longitude.is_some(),
                "Fill in both latitude and longitude, or neither.",
            )
            .finish()?;
        Ok(input)
    }
}
