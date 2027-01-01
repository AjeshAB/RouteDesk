//! Storing one check and what it says about the link.

use chrono::{DateTime, Utc};
use domain::{
    alerts::AlertRule,
    monitoring::{Limits, Measurement, MonitorTarget},
};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::ServiceResult;

/// Stores a check, adds it to the sums, and starts a new period if the status
/// changed.
pub(super) async fn save_check(
    pool: &PgPool,
    rules: &[AlertRule],
    target: &MonitorTarget,
    check: &Measurement,
    at: DateTime<Utc>,
) -> ServiceResult<()> {
    let link_id = target.link_id;
    let mut tx = pool.begin().await?;
    let Some(before) = db::link_monitors::lock_state(&mut tx, link_id).await? else {
        return Ok(());
    };
    db::link_checks::insert(&mut tx, link_id, at, target.address, check).await?;
    db::link_check_slots::add(&mut tx, link_id, at, check).await?;

    let limits = Limits::of_link(rules, target.target, &target.details);
    let change = before.after(limits.judge(check), &limits, at);
    let after = change.state;
    db::link_monitors::set_state(&mut tx, link_id, &after, !check.is_failed()).await?;

    if let Some((last_check, status)) = change.gap_from.zip(before.status) {
        db::link_status_periods::end(&mut tx, link_id, last_check).await?;
        if after.status == before.status {
            db::link_status_periods::start(&mut tx, link_id, status, at).await?;
        }
    }
    if let Some((status, since)) = after
        .status
        .zip(after.status_since)
        .filter(|_| after.status != before.status)
    {
        db::link_status_periods::end(&mut tx, link_id, since).await?;
        db::link_status_periods::start(&mut tx, link_id, status, since).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Ends the running period of a link that is not checked any more.
pub(super) async fn stop_monitoring(conn: &mut PgConnection, link_id: Uuid) -> ServiceResult<()> {
    db::link_status_periods::end_at_last_check(conn, link_id).await?;
    db::link_monitors::clear_state(conn, link_id).await?;
    Ok(())
}
