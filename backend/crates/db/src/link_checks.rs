//! The `link_checks` table: every check with its pings.

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use domain::{
    monitoring::{LinkCheck, Measurement, Tally},
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

/// Stores a check.
pub async fn insert(
    conn: &mut PgConnection,
    link_id: Uuid,
    at: DateTime<Utc>,
    address: IpAddr,
    check: &Measurement,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_checks (link_id, checked_at, address, round_trips, sent, received,
                                  min_ms, avg_ms, max_ms, jitter_ms)
         VALUES ($1, $2, $3::text::inet, $4, $5, $6, $7, $8, $9, $10)",
        link_id,
        at,
        address.to_string(),
        &check.round_trips as &[Option<f32>],
        i16::try_from(check.sent).unwrap_or(i16::MAX),
        i16::try_from(check.received).unwrap_or(i16::MAX),
        check.min_ms,
        check.avg_ms,
        check.max_ms,
        check.jitter_ms
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists the checks of a link, newest first, and counts all that match.
pub async fn list(
    conn: &mut PgConnection,
    link_id: Uuid,
    only_losses: bool,
    page: PageRequest,
) -> sqlx::Result<(Vec<LinkCheck>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT checked_at, host(address) AS "address!",
                  round_trips AS "round_trips: Vec<Option<f32>>", count(*) OVER () AS "total!"
           FROM link_checks
           WHERE link_id = $1 AND (NOT $2 OR received < sent)
           ORDER BY checked_at DESC LIMIT $3 OFFSET $4"#,
        link_id,
        only_losses,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let checks = rows
        .into_iter()
        .map(|row| LinkCheck {
            checked_at: row.checked_at,
            address: row.address,
            measurement: Measurement::new(row.round_trips),
        })
        .collect();
    Ok((checks, total))
}

/// Adds up the checks of a link for every few minutes, oldest first.
pub async fn points(
    conn: &mut PgConnection,
    link_id: Uuid,
    from: DateTime<Utc>,
    minutes: i32,
) -> sqlx::Result<Vec<(DateTime<Utc>, Tally)>> {
    let rows = sqlx::query!(
        r#"SELECT date_bin(make_interval(mins => $3), checked_at, TIMESTAMPTZ '2000-01-01 00:00Z')
                      AS "at!",
                  count(*) AS "checks!",
                  count(*) FILTER (WHERE received = 0) AS "failed_checks!",
                  sum(sent) AS "sent!", sum(received) AS "received!",
                  coalesce(sum(avg_ms::double precision * received), 0) AS "latency_sum_ms!",
                  min(min_ms) AS min_ms, max(max_ms) AS max_ms,
                  coalesce(sum(jitter_ms::double precision), 0) AS "jitter_sum_ms!",
                  count(jitter_ms) AS "jitter_checks!"
           FROM link_checks WHERE link_id = $1 AND checked_at >= $2
           GROUP BY 1 ORDER BY 1"#,
        link_id,
        from,
        minutes
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let tally = Tally {
                checks: row.checks,
                failed_checks: row.failed_checks,
                sent: row.sent,
                received: row.received,
                latency_sum_ms: row.latency_sum_ms,
                min_ms: row.min_ms,
                max_ms: row.max_ms,
                jitter_sum_ms: row.jitter_sum_ms,
                jitter_checks: row.jitter_checks,
            };
            (row.at, tally)
        })
        .collect())
}

/// The latency that 95 of 100 answered checks stayed below.
pub async fn p95(
    conn: &mut PgConnection,
    link_id: Uuid,
    from: DateTime<Utc>,
) -> sqlx::Result<Option<f64>> {
    sqlx::query_scalar!(
        "SELECT percentile_cont(0.95) WITHIN GROUP (ORDER BY avg_ms)
         FROM link_checks WHERE link_id = $1 AND checked_at >= $2",
        link_id,
        from
    )
    .fetch_one(conn)
    .await
}

/// Removes checks that are older than so many days.
pub async fn delete_old(conn: &mut PgConnection, days: i32) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "DELETE FROM link_checks WHERE checked_at < now() - make_interval(days => $1)",
        days
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
