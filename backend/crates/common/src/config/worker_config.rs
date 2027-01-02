//! The settings of the monitoring program.

use std::{
    env,
    net::{IpAddr, Ipv4Addr},
};

use super::env_reader::{ConfigError, optional, required};

/// Addresses that answer whenever the server itself is online: the public name
/// servers of Cloudflare and Google.
const STANDARD_REFERENCES: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)),
    IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)),
];

/// What the monitoring program needs. It gets no keys and no access to files,
/// because it has no use for them.
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Pinged when links do not answer, to find out whether it is our own
    /// internet connection that failed. Empty to skip that.
    pub reference_addresses: Vec<IpAddr>,
    /// Pings per second for all links together, from
    /// `MONITOR_PINGS_PER_SECOND`. Empty to use the standard rate.
    pub pings_per_second: Option<u32>,
}

impl WorkerConfig {
    /// Reads the settings, loading a local `.env` file first if there is one.
    pub fn from_env() -> Result<Self, ConfigError> {
        // A missing .env file is normal in production, so the result is ignored.
        let _ = dotenvy::dotenv();
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            reference_addresses: reference_addresses()?,
            pings_per_second: pings_per_second()?,
        })
    }
}

/// Reads the list of addresses. An empty one is different from none at all.
fn reference_addresses() -> Result<Vec<IpAddr>, ConfigError> {
    const NAME: &str = "MONITOR_REFERENCE_ADDRESSES";
    let Ok(list) = env::var(NAME) else {
        return Ok(STANDARD_REFERENCES.to_vec());
    };
    list.split(',')
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| {
            text.parse().map_err(|_| ConfigError::Invalid {
                name: NAME,
                reason: "write IP addresses with commas in between".to_owned(),
            })
        })
        .collect()
}

/// Reads the rate of pings. Whether it is in range is for the monitoring rules
/// to say.
fn pings_per_second() -> Result<Option<u32>, ConfigError> {
    const NAME: &str = "MONITOR_PINGS_PER_SECOND";
    optional(NAME)
        .map(|text| {
            text.trim().parse().map_err(|_| ConfigError::Invalid {
                name: NAME,
                reason: "write a whole number of pings per second".to_owned(),
            })
        })
        .transpose()
}
