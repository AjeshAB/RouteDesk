//! Two-step sign-in for one's own account: setting it up, backup codes and
//! turning it off.

mod confirm_setup;
mod get_status;
mod replace_backup_codes;
mod start_setup;
mod turn_off;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_status::get_two_factor_status))
        .routes(routes!(start_setup::start_two_factor_setup))
        .routes(routes!(confirm_setup::confirm_two_factor_setup))
        .routes(routes!(replace_backup_codes::replace_backup_codes))
        .routes(routes!(turn_off::turn_off_two_factor))
}

/// New backup codes, shown only this once.
#[derive(Serialize, ToSchema)]
pub struct BackupCodesResponse {
    /// Each works once in place of a code from the app.
    backup_codes: Vec<String>,
}

/// The password and a code, for changes that need both.
#[derive(Deserialize, ToSchema)]
pub struct PasswordAndCodeRequest {
    /// The person's password.
    password: String,
    /// A code from the app, or a backup code.
    code: String,
}
