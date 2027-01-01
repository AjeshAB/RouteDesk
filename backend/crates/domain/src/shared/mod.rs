//! Building blocks used by every feature.

mod calendar;
mod error;
mod money;
mod page;
mod placeholders;
mod record_owner;
mod stored_enum;
mod tidy;
mod validator;

pub use calendar::{add_days, fiscal_year, month_day};
pub use error::DomainError;
pub use money::{percent_of, plain_amount, share_of};
pub use page::{Page, PageRequest};
pub use placeholders::{explain_placeholder, fill_in, unknown_placeholder};
pub use record_owner::{RecordOwner, RecordOwnerKind};
pub(crate) use stored_enum::stored_enum;
pub use tidy::{tidy, tidy_list, tidy_required};
pub use validator::{FieldErrors, Validator};
