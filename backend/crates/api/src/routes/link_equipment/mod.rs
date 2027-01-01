//! Devices on a link.

mod create_equipment;
mod delete_equipment;
mod list_equipment;
mod update_equipment;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_equipment::list_equipment,
            create_equipment::create_equipment
        ))
        .routes(routes!(
            update_equipment::update_equipment,
            delete_equipment::delete_equipment
        ))
}
