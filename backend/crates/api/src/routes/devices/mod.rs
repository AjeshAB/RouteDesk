//! Logged-in devices.

mod list_devices;
mod revoke_device;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_devices::list_devices))
        .routes(routes!(revoke_device::revoke_device))
}
