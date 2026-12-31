//! Building blocks used by every feature.

mod error;
mod page;
mod validator;

pub use error::DomainError;
pub use page::{Page, PageRequest};
pub use validator::{FieldErrors, Validator};
