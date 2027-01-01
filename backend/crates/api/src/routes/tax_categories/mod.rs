//! Kinds of sales and their tax rates.

mod create_tax_category;
mod list_tax_categories;
mod set_tax_rates;
mod update_tax_category;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_tax_categories::list_tax_categories,
            create_tax_category::create_tax_category
        ))
        .routes(routes!(update_tax_category::update_tax_category))
        .routes(routes!(set_tax_rates::set_tax_rates))
}
