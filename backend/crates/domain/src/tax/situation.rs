//! Comparing where we are with where the service is used.

use crate::{places::Region, shared::stored_enum};

stored_enum! {
    /// Whose state decides about the tax.
    pub enum PlaceRule {
        /// The state of the site. The rule for fixed lines in India.
        Site = "site",
        /// The state in which the customer is registered.
        Customer = "customer",
    }
}

stored_enum! {
    /// How the place of supply relates to the seller.
    pub enum Situation {
        /// Both are in the same state.
        SameRegion = "same_region",
        /// Both are in the same union territory without a legislature.
        SameTerritory = "same_territory",
        /// Another state of the same country.
        OtherRegion = "other_region",
        /// A special economic zone, or abroad.
        ZeroRated = "zero_rated",
    }
}

/// Where a service is used, for tax purposes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlaceOfSupply {
    /// Country code.
    pub country: String,
    /// State code.
    pub region: Option<String>,
}

/// Finds the situation for a sale by a registered seller.
///
/// Returns `None` if a state is missing, because guessing it would put the
/// wrong tax on the invoice.
pub fn situation_of(
    seller: &PlaceOfSupply,
    seller_region: Option<&Region>,
    place: &PlaceOfSupply,
    is_zero_rated: bool,
) -> Option<Situation> {
    if is_zero_rated || seller.country != place.country {
        return Some(Situation::ZeroRated);
    }
    // A country without states, or a seller there without one.
    if seller.region.is_none() && place.region.is_none() {
        return Some(Situation::SameRegion);
    }
    Some(if seller.region.as_ref()? != place.region.as_ref()? {
        Situation::OtherRegion
    } else if seller_region.is_some_and(|region| region.is_territory) {
        Situation::SameTerritory
    } else {
        Situation::SameRegion
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(country: &str, region: &str) -> PlaceOfSupply {
        PlaceOfSupply {
            country: country.to_owned(),
            region: (!region.is_empty()).then(|| region.to_owned()),
        }
    }

    fn region(code: &str, is_territory: bool) -> Region {
        Region {
            code: code.to_owned(),
            name: code.to_owned(),
            tax_prefix: None,
            is_territory,
        }
    }

    #[test]
    fn compares_the_states() {
        let (kerala, home) = (place("IN", "KL"), region("KL", false));
        let find = |to: &PlaceOfSupply, zero| situation_of(&kerala, Some(&home), to, zero);
        assert_eq!(find(&place("IN", "KL"), false), Some(Situation::SameRegion));
        assert_eq!(
            find(&place("IN", "TN"), false),
            Some(Situation::OtherRegion)
        );
        assert_eq!(find(&place("IN", "KL"), true), Some(Situation::ZeroRated));
        assert_eq!(find(&place("AE", ""), false), Some(Situation::ZeroRated));
        assert_eq!(find(&place("IN", ""), false), None);
    }

    #[test]
    fn union_territories_are_a_case_of_their_own() {
        let ladakh = place("IN", "LA");
        assert_eq!(
            situation_of(&ladakh, Some(&region("LA", true)), &ladakh, false),
            Some(Situation::SameTerritory)
        );
    }
}
