//! Settings of a link's monitoring.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::is_pingable;
use crate::shared::{DomainError, tidy};

/// What people can set about the monitoring of a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MonitorInput {
    /// Whether it is checked at all.
    pub is_on: bool,
    /// Address to ping. Empty for the first static IP address of the link.
    pub address: Option<String>,
}

impl MonitorInput {
    /// Cleans the input and reads the address.
    pub fn checked(self) -> Result<(Self, Option<IpAddr>), DomainError> {
        let address = tidy(self.address)
            .map(|text| {
                text.parse().ok().filter(is_pingable).ok_or_else(|| {
                    DomainError::field("address", "Enter one IP address that belongs to the link.")
                })
            })
            .transpose()?;
        let input = Self {
            is_on: self.is_on,
            address: address.map(|address| address.to_string()),
        };
        Ok((input, address))
    }
}
