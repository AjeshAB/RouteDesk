//! Removes the content of deleted files.

use std::time::Duration;

use services::{AppContext, files::remove_leftovers};
use tokio::time::{MissedTickBehavior, interval};

/// Nobody waits for it, because a deleted file cannot be opened any more.
const EVERY: Duration = Duration::from_secs(10 * 60);

/// Clears the file storage at the start and then every ten minutes, as long as
/// the program runs. Several copies of the API can do this at the same time:
/// each leaves out what another one is working on.
pub async fn run_file_timer(ctx: AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = remove_leftovers(&ctx).await {
            tracing::error!(%error, "clearing the file storage failed");
        }
    }
}
