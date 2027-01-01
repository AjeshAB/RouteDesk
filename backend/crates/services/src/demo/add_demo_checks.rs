//! A made-up day of monitoring for the new demo links.

use std::collections::HashMap;

use chrono::{DateTime, DurationRound, TimeDelta, Utc};
use domain::{demo::demo_round_trips, monitoring::Measurement};

use super::add_demo_sites::MonitoredLink;
use crate::{AppContext, ServiceError, ServiceResult, monitoring::save_check};

/// How far back the made-up checks go.
const HOURS: u32 = 24;

/// Minutes between two made-up checks. Well under the longest gap that still
/// counts as monitored, and fewer rows than the worker's one minute.
const STEP_MINUTES: u32 = 2;

/// Stores a check every few minutes of the last day for each link, through the
/// same rules as the worker, so statuses, periods and sums all agree.
///
/// Only the given links get checks, never any other link in the database.
/// Returns how many checks were stored.
pub(super) async fn add_demo_checks(
    ctx: &AppContext,
    links: &[MonitoredLink],
) -> ServiceResult<usize> {
    if links.is_empty() {
        return Ok(0);
    }
    let mut conn = ctx.pool.acquire().await?;
    let rules = db::alert_rules::list(&mut conn).await?;
    let wanted: HashMap<_, _> = links.iter().map(|link| (link.link_id, link)).collect();
    let targets: Vec<_> = db::link_monitors::targets(&mut conn)
        .await?
        .into_iter()
        .filter(|target| wanted.contains_key(&target.link_id))
        .collect();
    drop(conn);

    let now = Utc::now()
        .duration_trunc(TimeDelta::minutes(1))
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    let mut stored = 0;
    for minutes_ago in (0..=HOURS * 60).rev().step_by(STEP_MINUTES as usize) {
        let at: DateTime<Utc> = now - TimeDelta::minutes(i64::from(minutes_ago));
        for target in &targets {
            let link = wanted[&target.link_id];
            let check = Measurement::new(demo_round_trips(link.health, link.seed, minutes_ago));
            save_check(&ctx.pool, &rules, target, &check, at).await?;
            stored += 1;
        }
    }
    Ok(stored)
}
