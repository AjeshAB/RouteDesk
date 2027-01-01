//! The optional details of records: which ones there are, and how an
//! administrator changes that.

mod create_custom_field;
mod list_fields;
mod set_field_rule;
mod shared;
mod update_custom_field;

pub use create_custom_field::create_custom_field;
pub use list_fields::list_fields;
pub use set_field_rule::set_field_rule;
pub use update_custom_field::update_custom_field;
