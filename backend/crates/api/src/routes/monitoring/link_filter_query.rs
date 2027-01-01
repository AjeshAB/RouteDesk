//! The filters that the lists of live monitoring share.

use domain::monitoring::MonitorFilter;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// Limits which links are shown or counted.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LinkFilterQuery {
    /// Part of a code, circuit, IP address, location, city, project or ISP.
    search: Option<String>,
    /// Only links of this project.
    project_id: Option<Uuid>,
    /// Only links at this location.
    location_id: Option<Uuid>,
    /// Only links of this ISP.
    isp_id: Option<Uuid>,
    /// Only links with this role.
    role_id: Option<Uuid>,
    /// Only links of this connection type.
    connection_type_id: Option<Uuid>,
    /// Only links in this state, as country and state code: IN-KL.
    region: Option<String>,
}

impl From<LinkFilterQuery> for MonitorFilter {
    fn from(query: LinkFilterQuery) -> Self {
        Self {
            search: query.search.filter(|text| !text.trim().is_empty()),
            project_id: query.project_id,
            location_id: query.location_id,
            isp_id: query.isp_id,
            role_id: query.role_id,
            connection_type_id: query.connection_type_id,
            region: query.region,
            // The services fill this in for customers.
            visible_to: None,
        }
    }
}
