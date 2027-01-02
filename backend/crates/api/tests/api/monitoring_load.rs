//! How long a round of checks takes for many links.
//!
//! These tests are left out of the normal run, because they take a while. Run
//! them with
//!
//! ```sh
//! cargo test -p api --test api monitoring_load -- --ignored --nocapture
//! ```
//!
//! `LOAD_LINKS` sets how many links are checked (10,000 unless set). The real
//! pings need the right to send them, as the worker does, and go to addresses
//! of this computer itself (127.x.y.z), which always answer, and to a test
//! range that never answers.

use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
    time::{Duration, Instant},
};

use async_trait::async_trait;
use chrono::Utc;
use domain::monitoring::PingRate;
use integrations::ping::{IcmpPinger, PingError, Pinger};
use services::monitoring::{Round, check_links};
use sqlx::PgPool;

/// One link in this many does not answer.
const DOWN_EVERY: usize = 10;

/// Links to check, from `LOAD_LINKS`.
fn link_count() -> usize {
    std::env::var("LOAD_LINKS")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(10_000)
}

/// Pings per second, from `LOAD_PINGS_PER_SECOND`, or the standard rate.
fn rate() -> PingRate {
    std::env::var("LOAD_PINGS_PER_SECOND")
        .ok()
        .and_then(|rate| rate.parse().ok())
        .map_or_else(PingRate::default, |rate| PingRate::new(rate).unwrap())
}

/// The address of link number `index`: on this computer, or in a range that
/// is reserved for documentation and never answers.
fn address_of(index: usize) -> IpAddr {
    let [_, _, high, low] = u32::try_from(index + 1).unwrap().to_be_bytes();
    if index.is_multiple_of(DOWN_EVERY) {
        IpAddr::V4(Ipv4Addr::new(198, 51, high, low))
    } else {
        IpAddr::V4(Ipv4Addr::new(127, 1, high, low))
    }
}

/// Adds so many live links, each with its own address to ping.
async fn add_links(pool: &PgPool, count: usize) {
    let addresses: Vec<String> = (0..count).map(|i| address_of(i).to_string()).collect();
    sqlx::query(
        "WITH project AS (
             INSERT INTO projects (id, name, status)
             VALUES (gen_random_uuid(), 'Load test', 'active') RETURNING id),
         location AS (
             INSERT INTO locations (id, project_id, name, status, country_code)
             SELECT gen_random_uuid(), id, 'Load test site', 'active', 'IN' FROM project
             RETURNING id),
         added AS (
             INSERT INTO links (id, location_id, isp_id, stage)
             SELECT gen_random_uuid(), location.id, (SELECT id FROM isps WHERE name = 'Jio'),
                    'live'
             FROM location, generate_series(1, cardinality($1::text[]))
             RETURNING id)
         INSERT INTO link_monitors (link_id, address)
         SELECT id, address::inet
         FROM (SELECT id, row_number() OVER (ORDER BY id) AS number FROM added) AS numbered
         JOIN unnest($1::text[]) WITH ORDINALITY AS given (address, number) USING (number)",
    )
    .bind(&addresses)
    .execute(pool)
    .await
    .unwrap();
}

/// Answers like the real pings take: one ping every half second, then up to
/// two seconds for the last answer. Links that do not answer wait the longest.
struct SlowPinger;

#[async_trait]
impl Pinger for SlowPinger {
    async fn ping(&self, address: IpAddr, count: u16) -> Result<Vec<Option<f32>>, PingError> {
        let sending = Duration::from_millis(500) * u32::from(count.saturating_sub(1));
        let IpAddr::V4(v4) = address else {
            return Ok(vec![None; count.into()]);
        };
        if v4.octets()[0] == 127 {
            tokio::time::sleep(sending + Duration::from_millis(20)).await;
            Ok(vec![Some(20.0); count.into()])
        } else {
            tokio::time::sleep(sending + Duration::from_secs(2)).await;
            Ok(vec![None; count.into()])
        }
    }
}

/// Runs two rounds, so that the second also updates links that have a status,
/// and prints how long each took.
async fn measure(pool: PgPool, pinger: Arc<dyn Pinger>, name: &str) {
    // Shows how long pinging took within a round.
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let count = link_count();
    add_links(&pool, count).await;
    let references = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    for round in 1..=2 {
        let start = Instant::now();
        let outcome = check_links(&pool, &pinger, &references, rate(), Utc::now())
            .await
            .unwrap();
        let seconds = start.elapsed().as_secs_f64();
        eprintln!("{name}: round {round} of {count} links took {seconds:.1} s");
        assert_eq!(outcome, Round::Done(count));
    }
    let (sent, received): (i64, i64) =
        sqlx::query_as("SELECT sum(sent)::bigint, sum(received)::bigint FROM link_checks")
            .fetch_one(&pool)
            .await
            .unwrap();
    eprintln!("{name}: {received} of {sent} pings answered");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
#[ignore = "takes a while; run it to measure a round"]
async fn a_round_with_slow_made_up_pings(pool: PgPool) {
    measure(pool, Arc::new(SlowPinger), "made-up pings").await;
}

#[sqlx::test(migrator = "db::MIGRATOR")]
#[ignore = "takes a while and needs the right to send pings"]
async fn a_round_with_real_pings(pool: PgPool) {
    let pinger = IcmpPinger::default();
    pinger.check().await.unwrap();
    measure(pool, Arc::new(pinger), "real pings").await;
}
