//! Keeping the clocks of tickets in line with their targets.

use chrono::Utc;
use domain::{ticket_targets::closest_target, tickets::ClockTarget};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Most clocks that one transaction works out again.
const BATCH: i64 = 500;

/// Works out how much time a ticket has left. Has to follow every change of its
/// status, type, priority or project, and every first reply.
pub(crate) async fn refresh_clock(conn: &mut PgConnection, ticket_id: Uuid) -> ServiceResult<()> {
    let Some(stored) = db::ticket_clocks::find(conn, ticket_id).await? else {
        return Ok(());
    };
    let targets = db::ticket_targets::list(conn).await?;
    let calendars = db::work_calendars::list(conn).await?;
    let warn_percent = db::ticket_settings::load(conn).await?.input.warn_percent;
    let target = closest_target(
        &targets,
        stored.project_id,
        stored.type_id,
        stored.priority_id,
    )
    .and_then(|target| {
        let calendar = calendars
            .iter()
            .find(|calendar| calendar.id == target.input.calendar_id)?;
        Some(ClockTarget {
            target: &target.input,
            calendar,
            warn_percent,
        })
    });
    let clock = stored.clock.updated(stored.ticket, target, Utc::now());
    db::ticket_clocks::update(conn, ticket_id, &clock).await?;
    Ok(())
}

/// Works out the clocks of all open tickets again, after targets or working hours
/// changed. What one transaction cannot do is left for the timer.
pub(crate) async fn refresh_all_clocks(conn: &mut PgConnection) -> ServiceResult<()> {
    db::ticket_clocks::mark_all_stale(conn).await?;
    refresh_stale_clocks(conn).await?;
    Ok(())
}

/// Works out clocks that are out of date, and returns whether more are left.
pub(super) async fn refresh_stale_clocks(conn: &mut PgConnection) -> ServiceResult<bool> {
    let ids = db::ticket_clocks::take_stale(conn, BATCH).await?;
    let is_full = ids.len() as i64 == BATCH;
    for id in ids {
        refresh_clock(conn, id).await?;
    }
    Ok(is_full)
}
