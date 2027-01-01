//! Who invoices of a project are addressed to.

mod create_billing_profile;
mod delete_billing_profile;
mod list_billing_profiles;
mod update_billing_profile;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_billing_profiles::list_billing_profiles,
            create_billing_profile::create_billing_profile
        ))
        .routes(routes!(
            update_billing_profile::update_billing_profile,
            delete_billing_profile::delete_billing_profile
        ))
}
