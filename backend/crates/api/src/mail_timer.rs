//! Sends and receives the emails of the helpdesk.

use std::time::Duration;

use services::{AppContext, ticket_emails};
use tokio::time::{MissedTickBehavior, interval};

/// A conversation by email should not wait for us.
const EVERY: Duration = Duration::from_secs(30);

/// Sends the emails that wait and reads the mailbox, at the start and then twice a
/// minute, as long as the program runs. Several copies of the API can do this at
/// the same time.
pub async fn run_mail_timer(ctx: AppContext) {
    tokio::join!(send(&ctx), receive(&ctx));
}

/// Apart from receiving, so that a slow mailbox does not hold up answers.
async fn send(ctx: &AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = ticket_emails::send_ticket_emails(ctx).await {
            tracing::error!(%error, "sending emails about tickets failed");
        }
    }
}

async fn receive(ctx: &AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = ticket_emails::receive_emails(ctx).await {
            tracing::error!(%error, "receiving emails failed");
        }
    }
}
