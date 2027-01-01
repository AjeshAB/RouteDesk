//! Checking all links once.

use std::{net::IpAddr, sync::Arc};

use chrono::{DateTime, Utc};
use domain::monitoring::{Measurement, MonitorTarget, PINGS_PER_CHECK};
use integrations::ping::Pinger;
use sqlx::{PgConnection, PgPool};
use tokio::{sync::Semaphore, task::JoinSet};

use super::save_check::{save_check, stop_monitoring};
use crate::{ServiceError, ServiceResult};

/// Links that are pinged at the same time. A check takes up to 7 seconds, so a
/// round of 2,000 links fits into a minute.
const AT_ONCE: usize = 250;

/// How a round went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// So many links were checked.
    Done(usize),
    /// Neither links nor the reference addresses answered. Our own connection is
    /// the likely reason, so nothing was stored.
    Offline,
    /// Another copy of the program was busy with a round.
    Busy,
}

/// Pings every live link and stores what was found, as of the time `at`.
///
/// Runs on a timer, so there is nobody whose permission could be checked.
pub async fn check_links(
    pool: &PgPool,
    pinger: &Arc<dyn Pinger>,
    reference_addresses: &[IpAddr],
    at: DateTime<Utc>,
) -> ServiceResult<Round> {
    // Held for the whole round, and given back at once when it is over.
    let mut lock = pool.begin().await?;
    if !db::link_monitors::try_lock(&mut lock).await? {
        return Ok(Round::Busy);
    }
    let round = run_round(&mut lock, pool, pinger, reference_addresses, at).await;
    lock.commit().await?;
    round
}

/// Checks all links. Each check is stored in a transaction of its own, so that a
/// link that is deleted meanwhile does not spoil the others.
async fn run_round(
    conn: &mut PgConnection,
    pool: &PgPool,
    pinger: &Arc<dyn Pinger>,
    reference_addresses: &[IpAddr],
    at: DateTime<Utc>,
) -> ServiceResult<Round> {
    let rules = db::alert_rules::list(conn).await?;
    let targets = db::link_monitors::targets(conn).await?;
    let ids: Vec<_> = targets.iter().map(|target| target.link_id).collect();
    for link_id in db::link_monitors::leftovers(conn, &ids).await? {
        let mut tx = pool.begin().await?;
        stop_monitoring(&mut tx, link_id).await?;
        tx.commit().await?;
    }

    let checks = ping_all(pinger, targets).await?;
    let has_failures = checks.iter().any(|(_, check)| check.is_failed());
    if has_failures && !is_online(pinger, reference_addresses).await? {
        return Ok(Round::Offline);
    }
    for (target, check) in &checks {
        save_check(pool, &rules, target, check, at).await?;
    }
    Ok(Round::Done(checks.len()))
}

/// Pings all links, many at the same time.
async fn ping_all(
    pinger: &Arc<dyn Pinger>,
    targets: Vec<MonitorTarget>,
) -> ServiceResult<Vec<(MonitorTarget, Measurement)>> {
    let places = Arc::new(Semaphore::new(AT_ONCE));
    let mut running = JoinSet::new();
    for target in targets {
        let (pinger, places) = (pinger.clone(), places.clone());
        running.spawn(async move {
            // The semaphore is never closed. Without a place, it would just go ahead.
            let _place = places.acquire().await;
            let pings = pinger.ping(target.address, PINGS_PER_CHECK).await;
            (target, pings)
        });
    }
    let mut checks = Vec::with_capacity(running.len());
    while let Some(finished) = running.join_next().await {
        let (target, pings) =
            finished.map_err(|error| ServiceError::Internal(error.to_string()))?;
        match pings {
            Ok(pings) => checks.push((target, Measurement::new(pings))),
            // For example an IPv6 address on a server that has no IPv6. That says
            // nothing about the link, and must not stop the others.
            Err(error) => tracing::error!(%error, link = %target.link_id, "a check failed"),
        }
    }
    Ok(checks)
}

/// Whether any of the reference addresses answers. Without any, we trust that we
/// are online.
async fn is_online(pinger: &Arc<dyn Pinger>, addresses: &[IpAddr]) -> ServiceResult<bool> {
    for address in addresses {
        let answers = pinger.ping(*address, 3).await?;
        if answers.iter().any(Option::is_some) {
            return Ok(true);
        }
    }
    Ok(addresses.is_empty())
}
