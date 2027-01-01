//! Rules that go by the time: silence, and targets that are near or missed.

use domain::ticket_rules::RuleTrigger;

use super::{
    run_rules::run_rule, search_scope::load_ticket_fields, settle_ticket::find,
    share_ticket::share_ticket, ticket_clock::refresh_clock,
};
use crate::{AppContext, ServiceResult};

/// Most tickets that one rule looks at in one run. The next ones have their turn a
/// minute later.
const BATCH: i64 = 200;

/// Lets these rules act. Each acts once on the same silence or target.
pub(super) async fn run_timed_rules(ctx: &AppContext) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    let mut rules = db::ticket_rules::list(&mut conn).await?;
    rules.retain(|rule| {
        rule.input.is_active
            && matches!(
                rule.input.trigger,
                RuleTrigger::Silent | RuleTrigger::DueSoon | RuleTrigger::Late
            )
    });
    let fields = load_ticket_fields(&mut conn).await?;
    for rule in &rules {
        for timed in db::ticket_rules::list_timed(&mut conn, rule, BATCH).await? {
            let id = timed.ticket_id;
            let mut tx = ctx.pool.begin().await?;
            db::tickets::lock(&mut tx, id).await?;
            db::ticket_rules::note_run(&mut tx, rule, &timed).await?;
            if run_rule(&mut tx, &fields, rule, id).await? {
                refresh_clock(&mut tx, id).await?;
                let ticket = find(&mut tx, id).await?;
                share_ticket(&mut tx, &ticket).await?;
            }
            tx.commit().await?;
        }
    }
    Ok(())
}
