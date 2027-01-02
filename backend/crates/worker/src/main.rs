//! Starts the monitoring program, which pings every live link once a minute.
//!
//! It runs apart from the API, so that links are still checked while the API is
//! updated or restarted.

mod check_timer;
mod cleanup_timer;

use std::{error::Error, sync::Arc};

use common::config::{ConfigError, WorkerConfig};
use domain::monitoring::PingRate;
use integrations::ping::IcmpPinger;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = WorkerConfig::from_env()?;
    let rate = config
        .pings_per_second
        .map_or(Ok(PingRate::default()), |rate| {
            PingRate::new(rate).map_err(|error| ConfigError::Invalid {
                name: "MONITOR_PINGS_PER_SECOND",
                reason: error.to_string(),
            })
        })?;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let pinger = IcmpPinger::default();
    // Better no program than one that reports every link as down.
    pinger.check().await?;
    let pool = db::connect(&config.database_url).await?;
    tracing::info!(%rate, "monitoring is running");

    tokio::spawn(cleanup_timer::run(pool.clone()));
    // Every check is stored at once, so the program can be stopped at any time.
    check_timer::run(pool, Arc::new(pinger), config.reference_addresses, rate).await;
    Ok(())
}
