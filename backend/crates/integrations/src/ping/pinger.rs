//! What every way of pinging has in common.

use std::net::IpAddr;

use async_trait::async_trait;

/// Pings could not be sent at all. An address that does not answer is no error.
#[derive(Debug, Clone, thiserror::Error)]
#[error("pings could not be sent: {0}")]
pub struct PingError(pub String);

/// Something that can ping.
#[async_trait]
pub trait Pinger: Send + Sync {
    /// Sends `count` pings to an address. Returns the milliseconds until each was
    /// answered, in order, and `None` for a lost one.
    async fn ping(&self, address: IpAddr, count: u16) -> Result<Vec<Option<f32>>, PingError>;
}
