//! Somebody whom a ticket could be emailed to.

use serde::Serialize;
use utoipa::ToSchema;

/// A customer login or contact of the project that a ticket is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct EmailContact {
    /// Their name.
    pub name: String,
    /// Their address, in small letters.
    pub address: String,
}
