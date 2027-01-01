//! Building blocks used by every feature.

mod error;
mod page;
mod tidy;
mod validator;

pub use error::DomainError;
pub use page::{Page, PageRequest};
pub use tidy::{tidy, tidy_required};
pub use validator::{FieldErrors, Validator};
