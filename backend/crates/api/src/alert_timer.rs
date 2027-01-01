//! Tells people what they have to know.

use std::time::Duration;

use services::{
    AppContext,
    alerts::{run_alerts, send_alert_emails},
};
use tokio::time::{MissedTickBehavior, interval};

/// Often enough for reminders and time windows, which count in minutes.
const EVERY: Duration = Duration::from_secs(60);

/// Looks for alerts at the start and then every minute, as long as the program
/// runs. Several copies of the API can do this at the same time: one works, the
/// others skip their turn.
pub async fn run_alert_timer(ctx: AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = run_alerts(&ctx).await {
            tracing::error!(%error, "looking for alerts failed");
        }
        // Emails of earlier runs may still wait, even if this one failed.
        if let Err(error) = send_alert_emails(&ctx).await {
            tracing::error!(%error, "sending alerts failed");
        }
    }
}
