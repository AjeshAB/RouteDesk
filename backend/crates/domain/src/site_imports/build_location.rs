//! Making a location from a row.

use super::{ImportReference, reference::profile_label, row_values::RowValues};
use crate::{
    lists::ListKey,
    locations::{LocationInput, LocationStatus},
    places::Country,
    shared::DomainError,
};

/// Builds and checks a location, by the same rules as the form.
pub(super) fn build_location(
    mut values: RowValues,
    name: String,
    reference: &ImportReference,
) -> Result<LocationInput, DomainError> {
    let country = find_country(values.text("country_code"), reference);
    let option = |list, label: Option<String>| {
        label
            .and_then(|label| reference.option(list, &label))
            .map(|option| option.id)
    };
    let billing_profile_id = values.text("billing_profile_id").and_then(|label| {
        reference
            .billing_profiles
            .iter()
            .find(|profile| profile_label(profile) == label)
            .map(|profile| profile.id)
    });
    LocationInput {
        name,
        billing_profile_id,
        type_id: option(ListKey::LocationType, values.text("type_id")),
        product_id: option(ListKey::Product, values.text("product_id")),
        status: values
            .text("status")
            .and_then(|label| {
                LocationStatus::ALL
                    .into_iter()
                    .find(|status| status.label() == label)
            })
            .unwrap_or(LocationStatus::Active),
        address: values.text("address"),
        city: values.text("city"),
        country_code: country.map_or_else(String::new, |country| country.code.clone()),
        region_code: values
            .text("region_code")
            .map(|typed| region_code(country, typed)),
        postal_code: values.text("postal_code"),
        latitude: values.number("latitude"),
        longitude: values.number("longitude"),
        details: values.into_details(),
    }
    .checked(country, &reference.location_fields)
}

/// The country of a row. It can be left out while there is only one.
fn find_country(name: Option<String>, reference: &ImportReference) -> Option<&Country> {
    match (name, reference.countries.as_slice()) {
        (Some(name), countries) => countries.iter().find(|country| country.name == name),
        (None, [only]) => Some(only),
        (None, _) => None,
    }
}

/// Finds the code of a state by its name or code. An unknown one stays as it
/// is, so that the check of the location reports it.
fn region_code(country: Option<&Country>, typed: String) -> String {
    let wanted = typed.to_lowercase();
    country
        .and_then(|country| {
            country.regions.iter().find(|region| {
                region.name.to_lowercase() == wanted || region.code.to_lowercase() == wanted
            })
        })
        .map_or(typed, |region| region.code.clone())
}
