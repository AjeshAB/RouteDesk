//! Makes invoices on the day they are due.

use std::time::Duration;

use services::{AppContext, invoices::run_all_billing};
use tokio::time::{MissedTickBehavior, interval};

/// An hour is often enough for invoices to appear early on the day in every time
/// zone.
const EVERY: Duration = Duration::from_secs(60 * 60);

/// Creates due invoices at the start and then every hour, as long as the program
/// runs. Several copies of the API can do this at the same time: the work on a
/// project is locked, and what is invoiced is not due any more.
pub async fn run_billing_timer(ctx: AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = run_all_billing(&ctx).await {
            tracing::error!(%error, "the billing run failed");
        }
    }
}
