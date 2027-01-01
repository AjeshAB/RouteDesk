//! Choosing what a report is added up by.

use domain::reports::ReportGrouping;
use serde::Deserialize;
use utoipa::IntoParams;

/// What to add up by.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReportGroupingQuery {
    /// What the sums are for.
    pub group_by: ReportGrouping,
}
