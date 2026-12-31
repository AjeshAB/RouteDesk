//! The two portals behind the one login.

use std::str::FromStr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Which portal a role opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Portal {
    /// For customers, limited to their own organisations.
    Customer,
    /// For internal staff.
    Operations,
}

impl Portal {
    /// The value stored in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Operations => "operations",
        }
    }
}

impl FromStr for Portal {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "customer" => Ok(Self::Customer),
            "operations" => Ok(Self::Operations),
            other => Err(format!("unknown portal {other:?}")),
        }
    }
}
