//! The optional details of projects, locations, ISPs, links and equipment.
//!
//! There are well over a hundred of them and hardly any rule depends on their
//! values. So they are described as data in the [`catalogue`] and stored
//! together as [`Details`]. The forms, the checks and the history all follow
//! that description: adding a field is one line, without a migration.

pub mod catalogue;
mod definition;
mod details;

pub use catalogue::RecordKind;
pub use definition::{Field, FieldGroup, FieldType};
pub use details::Details;
