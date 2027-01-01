//! What happens to tickets while nobody does anything.

use crate::{AppContext, ServiceResult};

use super::{
    follow_isp_dues::follow_isp_dues, follow_outages::follow_outages,
    run_timed_rules::run_timed_rules, ticket_clock::refresh_stale_clocks,
};

/// Works out clocks again after a change of the targets, raises tickets for links
/// that are down and for payments to ISPs, and lets those rules act that go by the time. Runs on a timer,
/// so there is nobody whose permission could be checked.
///
/// Several copies of the program can run this: one works, the others skip their
/// turn.
pub async fn run_ticket_timer(ctx: &AppContext) -> ServiceResult<()> {
    let mut turn = ctx.pool.begin().await?;
    if !db::ticket_timer::try_lock(&mut turn).await? {
        return Ok(());
    }
    loop {
        let mut tx = ctx.pool.begin().await?;
        let has_more = refresh_stale_clocks(&mut tx).await?;
        tx.commit().await?;
        if !has_more {
            break;
        }
    }
    follow_outages(ctx).await?;
    follow_isp_dues(ctx).await?;
    run_timed_rules(ctx).await?;
    turn.commit().await?;
    Ok(())
}
