//! Pinging addresses on the internet.

mod icmp_pinger;
mod memory_pinger;
mod pinger;

pub use icmp_pinger::IcmpPinger;
pub use memory_pinger::MemoryPinger;
pub use pinger::{PingError, Pinger};
