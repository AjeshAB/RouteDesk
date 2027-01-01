//! Our own registrations, which send invoices.

mod create_seller;
mod delete_seller;
mod list_sellers;
mod update_seller;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_sellers::list_sellers,
            create_seller::create_seller
        ))
        .routes(routes!(
            update_seller::update_seller,
            delete_seller::delete_seller
        ))
}
