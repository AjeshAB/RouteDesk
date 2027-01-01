//! Kinds of sales and their tax rates.

mod create_tax_category;
mod list_tax_categories;
mod set_tax_rates;
mod shared;
mod update_tax_category;

pub use create_tax_category::create_tax_category;
pub use list_tax_categories::list_tax_categories;
pub use set_tax_rates::set_tax_rates;
pub use update_tax_category::update_tax_category;
