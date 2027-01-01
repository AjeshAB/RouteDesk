//! Removes old checks.

use std::time::Duration;

use services::monitoring::delete_old_checks;
use sqlx::PgPool;
use tokio::time::{MissedTickBehavior, interval};

/// Often, so that there is never much to remove at once.
const EVERY: Duration = Duration::from_secs(60 * 60);

/// Removes old checks at the start and then every hour, as long as the program
/// runs.
pub async fn run(pool: PgPool) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        match delete_old_checks(&pool).await {
            Ok(0) => {}
            Ok(checks) => tracing::info!(checks, "removed old checks"),
            Err(error) => tracing::error!(%error, "removing old checks failed"),
        }
    }
}
