//! Projects: one for each customer.

mod billing_profile;
mod project;

pub use billing_profile::{BillingProfile, BillingProfileInput};
pub use project::{Project, ProjectFilter, ProjectInput, ProjectStatus};
