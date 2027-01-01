//! Sends the reports that go out by email.

use std::time::Duration;

use services::{
    AppContext,
    email_reports::{run_email_reports, send_report_emails},
};
use tokio::time::{MissedTickBehavior, interval};

/// Reports go out at a time of the day, in minutes.
const EVERY: Duration = Duration::from_secs(60);

/// Writes the reports whose time has come and sends them, at the start and then
/// every minute, as long as the program runs. Several copies of the API can do this
/// at the same time: one writes, and each email is sent by one of them.
pub async fn run_email_report_timer(ctx: AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = run_email_reports(&ctx).await {
            tracing::error!(%error, "writing reports failed");
        }
        // Emails of earlier runs may still wait, even if this one failed.
        if let Err(error) = send_report_emails(&ctx).await {
            tracing::error!(%error, "sending reports failed");
        }
    }
}
