//! The optional details of projects, locations, ISPs, links, equipment
//! and tickets.
//!
//! There are well over a hundred of them and hardly any rule depends on their
//! values. So they are described as data in the [`catalogue`] and stored
//! together as [`Details`]. The forms, the checks and the history all follow
//! that description: adding a field is one line, without a migration.
//!
//! An administrator can go further without code: hide a field, require it, or
//! add a [`CustomField`]. [`RecordFields`] is the result, and what the rest of
//! the program works with.

pub mod catalogue;
mod custom_field;
mod definition;
mod details;
mod field_rule;
mod record_fields;
mod required_from;

pub use catalogue::RecordKind;
pub use custom_field::{CustomField, CustomFieldInput, NewCustomField};
pub use definition::{Field, FieldGroup, FieldType};
pub use details::Details;
pub use field_rule::{FieldRule, FieldSetting};
pub use record_fields::{RecordField, RecordFieldGroup, RecordFields};
pub use required_from::RequiredFrom;
