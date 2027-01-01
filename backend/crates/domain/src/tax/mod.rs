//! Which tax applies to a sale.
//!
//! Names and rates are data. The code only knows four situations, and takes the
//! taxes that an administrator entered for the one that fits.

mod category;
mod situation;

pub use category::{RateInput, RateSetInput, TaxCategory, TaxCategoryInput, TaxRate};
pub use situation::{PlaceOfSupply, PlaceRule, Situation, situation_of};
