//! Choosing what a report is about in the address of a request.

use chrono::NaiveDate;
use domain::reports::{DateBasis, ReportFilter};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// Limits a report.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReportFilterQuery {
    /// Which day decides whether something is in the report.
    basis: DateBasis,
    /// First day.
    from: Option<NaiveDate>,
    /// Last day.
    to: Option<NaiveDate>,
    /// Only this project.
    project_id: Option<Uuid>,
    /// Only this ISP.
    isp_id: Option<Uuid>,
}

impl From<ReportFilterQuery> for ReportFilter {
    fn from(query: ReportFilterQuery) -> Self {
        Self {
            basis: query.basis,
            from: query.from,
            to: query.to,
            project_id: query.project_id,
            isp_id: query.isp_id,
        }
    }
}
