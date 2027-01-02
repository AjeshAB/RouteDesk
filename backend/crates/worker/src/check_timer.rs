//! Checks all links on time.

use std::{net::IpAddr, sync::Arc, time::Duration};

use chrono::Utc;
use domain::monitoring::{CHECK_EVERY_SECONDS, PingRate};
use integrations::ping::Pinger;
use services::monitoring::{Round, check_links};
use sqlx::PgPool;
use tokio::time::{Instant, MissedTickBehavior, interval};

/// Checks all links at the start and then every minute, as long as the program
/// runs, sending pings at the given rate.
pub async fn run(
    pool: PgPool,
    pinger: Arc<dyn Pinger>,
    reference_addresses: Vec<IpAddr>,
    rate: PingRate,
) {
    let every = Duration::from_secs(CHECK_EVERY_SECONDS.into());
    let mut timer = interval(every);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        let start = Instant::now();
        match check_links(&pool, &pinger, &reference_addresses, rate, Utc::now()).await {
            Ok(Round::Done(links)) => {
                let seconds = start.elapsed().as_secs();
                tracing::info!(links, seconds, "checked all links");
                if start.elapsed() > every {
                    tracing::warn!("a round takes longer than the time between two of them");
                }
            }
            Ok(Round::Offline) => tracing::warn!(
                "neither links nor the reference addresses answer: this server seems to be \
                 offline, so nothing was stored"
            ),
            Ok(Round::Busy) => tracing::warn!("another copy of this program is checking links"),
            Err(error) => tracing::error!(%error, "checking links failed"),
        }
    }
}
