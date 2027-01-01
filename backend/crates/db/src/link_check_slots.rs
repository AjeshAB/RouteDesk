//! The `link_check_slots` table: sums of the checks in every half hour.

use chrono::{DateTime, Utc};
use domain::monitoring::{Measurement, Tally};
use sqlx::PgConnection;
use uuid::Uuid;

/// Sums with the time or the hour they belong to.
struct SlotRow<Key> {
    key: Key,
    checks: i64,
    failed_checks: i64,
    sent: i64,
    received: i64,
    latency_sum_ms: f64,
    min_ms: Option<f32>,
    max_ms: Option<f32>,
    jitter_sum_ms: f64,
    jitter_checks: i64,
}

impl<Key> SlotRow<Key> {
    fn into_pair(self) -> (Key, Tally) {
        let tally = Tally {
            checks: self.checks,
            failed_checks: self.failed_checks,
            sent: self.sent,
            received: self.received,
            latency_sum_ms: self.latency_sum_ms,
            min_ms: self.min_ms,
            max_ms: self.max_ms,
            jitter_sum_ms: self.jitter_sum_ms,
            jitter_checks: self.jitter_checks,
        };
        (self.key, tally)
    }
}

/// Adds a check to the half hour it was made in.
pub async fn add(
    conn: &mut PgConnection,
    link_id: Uuid,
    at: DateTime<Utc>,
    check: &Measurement,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_check_slots AS slot
             (link_id, slot_start, checks, failed_checks, sent, received, latency_sum_ms,
              min_ms, max_ms, jitter_sum_ms, jitter_checks)
         VALUES ($1, date_bin('30 minutes', $2, TIMESTAMPTZ '2000-01-01 00:00Z'), 1, $3, $4, $5,
                 $6, $7, $8, coalesce($9::real, 0), num_nonnulls($9::real))
         ON CONFLICT (link_id, slot_start) DO UPDATE
         SET checks = slot.checks + 1,
             failed_checks = slot.failed_checks + excluded.failed_checks,
             sent = slot.sent + excluded.sent,
             received = slot.received + excluded.received,
             latency_sum_ms = slot.latency_sum_ms + excluded.latency_sum_ms,
             min_ms = least(slot.min_ms, excluded.min_ms),
             max_ms = greatest(slot.max_ms, excluded.max_ms),
             jitter_sum_ms = slot.jitter_sum_ms + excluded.jitter_sum_ms,
             jitter_checks = slot.jitter_checks + excluded.jitter_checks",
        link_id,
        at,
        i32::from(check.is_failed()),
        i32::from(check.sent),
        i32::from(check.received),
        f64::from(check.avg_ms.unwrap_or_default()) * f64::from(check.received),
        check.min_ms,
        check.max_ms,
        check.jitter_ms
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Adds up the checks of a link for every so many minutes, oldest first. Days
/// begin at midnight in the given time zone.
pub async fn points(
    conn: &mut PgConnection,
    link_id: Uuid,
    from: DateTime<Utc>,
    minutes: i32,
    time_zone: &str,
) -> sqlx::Result<Vec<(DateTime<Utc>, Tally)>> {
    let rows = sqlx::query_as!(
        SlotRow::<DateTime<Utc>>,
        r#"SELECT date_bin(make_interval(mins => $3), slot_start,
                           TIMESTAMP '2000-01-01 00:00' AT TIME ZONE $4) AS "key!",
                  sum(checks) AS "checks!", sum(failed_checks) AS "failed_checks!",
                  sum(sent) AS "sent!", sum(received) AS "received!",
                  sum(latency_sum_ms) AS "latency_sum_ms!", min(min_ms) AS min_ms,
                  max(max_ms) AS max_ms, sum(jitter_sum_ms) AS "jitter_sum_ms!",
                  sum(jitter_checks) AS "jitter_checks!"
           FROM link_check_slots WHERE link_id = $1 AND slot_start >= $2
           GROUP BY 1 ORDER BY 1"#,
        link_id,
        from,
        minutes,
        time_zone
    )
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(SlotRow::into_pair).collect())
}

/// Adds up the checks of a link by hour of the day, where the link is.
pub async fn hours_of_day(
    conn: &mut PgConnection,
    link_id: Uuid,
    from: DateTime<Utc>,
    time_zone: &str,
) -> sqlx::Result<Vec<(i32, Tally)>> {
    let rows = sqlx::query_as!(
        SlotRow::<i32>,
        r#"SELECT extract(hour FROM slot_start AT TIME ZONE $3)::integer AS "key!",
                  sum(checks) AS "checks!", sum(failed_checks) AS "failed_checks!",
                  sum(sent) AS "sent!", sum(received) AS "received!",
                  sum(latency_sum_ms) AS "latency_sum_ms!", min(min_ms) AS min_ms,
                  max(max_ms) AS max_ms, sum(jitter_sum_ms) AS "jitter_sum_ms!",
                  sum(jitter_checks) AS "jitter_checks!"
           FROM link_check_slots WHERE link_id = $1 AND slot_start >= $2
           GROUP BY 1 ORDER BY 1"#,
        link_id,
        from,
        time_zone
    )
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(SlotRow::into_pair).collect())
}
