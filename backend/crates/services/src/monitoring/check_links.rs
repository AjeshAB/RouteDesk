//! Checking all links once.

use std::{net::IpAddr, sync::Arc};

use chrono::{DateTime, Utc};
use domain::{
    alerts::AlertRule,
    monitoring::{Measurement, MonitorTarget, PINGS_PER_CHECK, PingRate},
};
use integrations::ping::Pinger;
use sqlx::{PgConnection, PgPool};
use tokio::{
    sync::{
        Semaphore,
        mpsc::{UnboundedSender, unbounded_channel},
    },
    task::JoinSet,
    time::{Instant, sleep_until},
};

use super::save_check::{save_check, stop_monitoring};
use crate::{ServiceError, ServiceResult};

/// Checks that are stored at the same time, each in a transaction of its own.
/// The program's pool has 20 connections, and the round holds one of them.
const SAVES_AT_ONCE: usize = 12;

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

/// Pings every live link and stores what was found, as of the time `at`. The
/// checks start evenly at the given `rate`.
///
/// Runs on a timer, so there is nobody whose permission could be checked.
pub async fn check_links(
    pool: &PgPool,
    pinger: &Arc<dyn Pinger>,
    reference_addresses: &[IpAddr],
    rate: PingRate,
    at: DateTime<Utc>,
) -> ServiceResult<Round> {
    // Held for the whole round, and given back at once when it is over.
    let mut lock = pool.begin().await?;
    if !db::link_monitors::try_lock(&mut lock).await? {
        return Ok(Round::Busy);
    }
    let round = run_round(&mut lock, pool, pinger, reference_addresses, rate, at).await;
    lock.commit().await?;
    round
}

/// Checks all links. Each check is stored in a transaction of its own, so that a
/// link that is deleted meanwhile does not spoil the others.
///
/// Checks are stored while the others are still running. Those that failed are
/// held back until some link has answered, because until then our own
/// connection could be the reason.
async fn run_round(
    conn: &mut PgConnection,
    pool: &PgPool,
    pinger: &Arc<dyn Pinger>,
    reference_addresses: &[IpAddr],
    rate: PingRate,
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

    let start = Instant::now();
    let (finished, mut results) = unbounded_channel();
    // Stopped, with every check it started, if storing fails.
    let mut pinging = JoinSet::new();
    pinging.spawn(ping_all(pinger.clone(), targets, rate, finished));
    let mut saver = Saver::new(pool, rules, at);
    let mut held_back = Vec::new();
    let mut has_answers = false;
    while let Some((target, check)) = results.recv().await {
        if has_answers {
            saver.save(target, check).await?;
        } else if check.is_failed() {
            held_back.push((target, check));
        } else {
            has_answers = true;
            for (target, check) in held_back.drain(..) {
                saver.save(target, check).await?;
            }
            saver.save(target, check).await?;
        }
    }
    while let Some(finished) = pinging.join_next().await {
        finished.map_err(|error| ServiceError::Internal(error.to_string()))?;
    }
    let ping_seconds = start.elapsed().as_secs_f32();

    if !held_back.is_empty() {
        if !is_online(pinger, reference_addresses).await? {
            return Ok(Round::Offline);
        }
        for (target, check) in held_back {
            saver.save(target, check).await?;
        }
    }
    let links = saver.finish().await?;
    let seconds = start.elapsed().as_secs_f32();
    tracing::info!(links, ping_seconds, seconds, "round finished");
    Ok(Round::Done(links))
}

/// Pings all links and hands over each check as soon as it is done. The checks
/// start one after the other at the given rate, so pings leave in a steady
/// stream, and as many run at the same time as that allows: at 10,000 pings a
/// second about 6,500.
///
/// No socket is opened per check, so the number running at once is limited by
/// memory only, a few kilobytes each.
async fn ping_all(
    pinger: Arc<dyn Pinger>,
    targets: Vec<MonitorTarget>,
    rate: PingRate,
    finished: UnboundedSender<(MonitorTarget, Measurement)>,
) {
    let start = Instant::now();
    let mut running = JoinSet::new();
    for (number, target) in targets.into_iter().enumerate() {
        // Waiting for the start time of each check keeps a late timer from
        // adding up: a check that starts late is followed by the next at once.
        sleep_until(start + rate.start_of_check(number)).await;
        let (pinger, finished) = (pinger.clone(), finished.clone());
        running.spawn(async move {
            match pinger.ping(target.address, PINGS_PER_CHECK).await {
                // Only fails once the round is given up, which needs no answer.
                Ok(pings) => drop(finished.send((target, Measurement::new(pings)))),
                // For example an IPv6 address on a server that has no IPv6. That
                // says nothing about the link, and must not stop the others.
                Err(error) => tracing::error!(%error, link = %target.link_id, "a check failed"),
            }
        });
        // Finished checks are cleared away, so they do not pile up.
        while running.try_join_next().is_some() {}
    }
    while running.join_next().await.is_some() {}
}

/// Stores checks, several at the same time. They touch different links, so they
/// cannot hold each other up.
struct Saver {
    pool: PgPool,
    rules: Arc<[AlertRule]>,
    at: DateTime<Utc>,
    places: Arc<Semaphore>,
    running: JoinSet<ServiceResult<()>>,
    saved: usize,
}

impl Saver {
    fn new(pool: &PgPool, rules: Vec<AlertRule>, at: DateTime<Utc>) -> Self {
        Self {
            pool: pool.clone(),
            rules: rules.into(),
            at,
            places: Arc::new(Semaphore::new(SAVES_AT_ONCE)),
            running: JoinSet::new(),
            saved: 0,
        }
    }

    /// Starts storing a check once a place is free. Returns the failure of an
    /// earlier one, which stops the round as storing them one after the other
    /// would.
    async fn save(&mut self, target: MonitorTarget, check: Measurement) -> ServiceResult<()> {
        // The semaphore is never closed, so this always gets a place.
        let place = self
            .places
            .clone()
            .acquire_owned()
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?;
        let (pool, rules, at) = (self.pool.clone(), self.rules.clone(), self.at);
        self.running.spawn(async move {
            let _place = place;
            save_check(&pool, &rules, &target, &check, at).await
        });
        while let Some(finished) = self.running.try_join_next() {
            Self::count(&mut self.saved, finished)?;
        }
        Ok(())
    }

    /// Waits for the rest and says how many checks were stored.
    async fn finish(mut self) -> ServiceResult<usize> {
        while let Some(finished) = self.running.join_next().await {
            Self::count(&mut self.saved, finished)?;
        }
        Ok(self.saved)
    }

    fn count(
        saved: &mut usize,
        finished: Result<ServiceResult<()>, tokio::task::JoinError>,
    ) -> ServiceResult<()> {
        finished.map_err(|error| ServiceError::Internal(error.to_string()))??;
        *saved += 1;
        Ok(())
    }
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

#[cfg(test)]
mod tests {
    use std::{net::Ipv4Addr, time::Duration};

    use async_trait::async_trait;
    use domain::{alerts::AlertTarget, fields::Details};
    use integrations::ping::PingError;
    use uuid::Uuid;

    use super::*;

    /// Takes as long as real pings: one every half second, and two more seconds
    /// for the last answer of an address that does not answer.
    struct SlowPinger;

    #[async_trait]
    impl Pinger for SlowPinger {
        async fn ping(&self, address: IpAddr, count: u16) -> Result<Vec<Option<f32>>, PingError> {
            let answers = address != IpAddr::V4(Ipv4Addr::UNSPECIFIED);
            let wait = if answers { 20 } else { 2_000 };
            let sending = Duration::from_millis(500) * u32::from(count - 1);
            tokio::time::sleep(sending + Duration::from_millis(wait)).await;
            Ok(vec![answers.then_some(20.0); count.into()])
        }
    }

    fn targets(count: usize) -> Vec<MonitorTarget> {
        (0..count)
            .map(|number| MonitorTarget {
                target: AlertTarget {
                    project_id: None,
                    location_id: None,
                    link_id: None,
                },
                link_id: Uuid::now_v7(),
                // One link in ten does not answer.
                address: if number.is_multiple_of(10) {
                    IpAddr::V4(Ipv4Addr::UNSPECIFIED)
                } else {
                    IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10))
                },
                details: Details::default(),
            })
            .collect()
    }

    /// Pings the links and returns the checks and how long it took.
    async fn ping(count: usize, rate: PingRate) -> (Vec<Measurement>, Duration) {
        let start = Instant::now();
        let (finished, mut results) = unbounded_channel();
        ping_all(Arc::new(SlowPinger), targets(count), rate, finished).await;
        let mut checks = Vec::new();
        while let Some((_, check)) = results.recv().await {
            checks.push(check);
        }
        (checks, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn ten_thousand_links_are_pinged_in_a_quarter_of_a_minute() {
        let (checks, took) = ping(10_000, PingRate::default()).await;
        // The last check starts after 10 seconds and lasts 6.5 seconds.
        assert!(took < Duration::from_secs(17), "{took:?}");
        assert_eq!(checks.len(), 10_000);
        let failed = checks.iter().filter(|check| check.is_failed()).count();
        assert_eq!(failed, 1_000);
    }

    #[tokio::test(start_paused = true)]
    async fn a_lower_rate_spreads_the_checks_out() {
        let (checks, took) = ping(1_000, PingRate::new(1_000).unwrap()).await;
        assert_eq!(checks.len(), 1_000);
        assert!(took >= Duration::from_secs(10), "{took:?}");
        assert!(took < Duration::from_secs(17), "{took:?}");
    }
}
