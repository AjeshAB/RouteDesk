//! Looks after tickets while nobody does.

use std::time::Duration;

use services::{AppContext, tickets};
use tokio::time::{MissedTickBehavior, interval};

/// Targets and rules count in minutes.
const EVERY: Duration = Duration::from_secs(60);

/// Lets links that are down and the time act on tickets, at the start and then
/// every minute, as long as the program runs. Several copies of the API can do
/// this at the same time: one works, the others skip their turn.
pub async fn run_ticket_timer(ctx: AppContext) {
    let mut timer = interval(EVERY);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = tickets::run_ticket_timer(&ctx).await {
            tracing::error!(%error, "looking after tickets failed");
        }
    }
}
