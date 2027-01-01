//! The description of the API that the frontend's client is generated from.

use domain::{
    change_log::EntityType,
    expenses::ExpenseKind,
    monitoring::{AnalyticsRange, GroupBy, GroupSort, LiveSort, ReportSort},
    noc_wall::{WallSort, WallStatus},
    reports::{DateBasis, ReportGrouping},
};
use utoipa::OpenApi;

/// General information. The endpoints are added by the router.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "RouteDesk API",
        description = "Signed-in endpoints use the session cookie set by the login endpoint."
    ),
    // Only used in query strings, where the router does not find them by itself.
    components(schemas(AnalyticsRange, DateBasis, EntityType, ExpenseKind, GroupBy, GroupSort, LiveSort, ReportGrouping, ReportSort, WallSort, WallStatus))
)]
pub struct ApiInfo;

/// Returns the complete description as formatted JSON.
pub fn openapi_document() -> serde_json::Result<String> {
    let (_, document) = crate::routes::router().split_for_parts();
    serde_json::to_string_pretty(&document)
}
