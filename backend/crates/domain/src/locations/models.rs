//! Location records.

use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::fields::Details;

/// Where a location stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LocationStatus {
    /// Not open yet.
    Planned,
    /// In use.
    Active,
    /// Shut down.
    Closed,
}

impl LocationStatus {
    /// Every status, in order.
    pub const ALL: [Self; 3] = [Self::Planned, Self::Active, Self::Closed];

    /// Name shown to people.
    pub fn label(self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::Active => "Active",
            Self::Closed => "Closed",
        }
    }

    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Closed => "closed",
        }
    }
}

impl FromStr for LocationStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
            .ok_or_else(|| format!("unknown location status {value:?}"))
    }
}

/// A site.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Location {
    /// Location id.
    pub id: Uuid,
    /// Readable code, such as L-0001.
    pub code: String,
    /// The project it belongs to.
    pub project_id: Uuid,
    /// Name of that project.
    pub project_name: String,
    /// Who its invoices are addressed to.
    pub billing_profile_id: Option<Uuid>,
    /// Legal name on that billing profile.
    pub billing_profile_name: Option<String>,
    /// Name, unique within the project.
    pub name: String,
    /// Kind of site.
    pub type_id: Option<Uuid>,
    /// Name of that kind.
    pub type_name: Option<String>,
    /// What is sold there.
    pub product_id: Option<Uuid>,
    /// Name of that product.
    pub product_name: Option<String>,
    /// Where it stands.
    pub status: LocationStatus,
    /// Street address.
    pub address: Option<String>,
    /// City.
    pub city: Option<String>,
    /// Country code.
    pub country_code: String,
    /// State code.
    pub region_code: Option<String>,
    /// Name of the state.
    pub region_name: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// Position on the map, in degrees north.
    pub latitude: Option<f64>,
    /// Position on the map, in degrees east.
    pub longitude: Option<f64>,
    /// Optional details.
    pub details: Details,
    /// Number of links.
    pub link_count: i64,
    /// When it was added.
    pub created_at: DateTime<Utc>,
}

/// Limits a list of locations. Empty fields do not limit anything.
#[derive(Debug, Clone, Default)]
pub struct LocationFilter {
    /// Part of a name, code, city, address or project name.
    pub search: Option<String>,
    /// Only locations of this project.
    pub project_id: Option<Uuid>,
    /// Only locations with this status.
    pub status: Option<LocationStatus>,
    /// Only locations that this customer login can see.
    pub visible_to: Option<Uuid>,
}
