//! Setting up, using and turning off two-step sign-in, for one's own account.
//!
//! These services take a [`SignedIn`](crate::auth::SignedIn) rather than an
//! `Actor`: they are only ever about the person's own login, and they must work
//! for somebody whose role insists on a setup they have not done yet.

mod confirm_setup;
mod get_status;
mod replace_backup_codes;
pub(crate) mod shared;
mod start_setup;
mod turn_off;

pub use confirm_setup::confirm_setup;
pub use get_status::get_status;
pub use replace_backup_codes::replace_backup_codes;
pub use start_setup::start_setup;
pub use turn_off::turn_off;
