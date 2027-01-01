//! The `link_status_periods` table: when a link was up, weak or down.

use chrono::{DateTime, Utc};
use domain::monitoring::{LinkStatus, StatusPeriod};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Starts a period. End the running one first.
pub async fn start(
    conn: &mut PgConnection,
    link_id: Uuid,
    status: LinkStatus,
    at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_status_periods (link_id, status, started_at) VALUES ($1, $2, $3)",
        link_id,
        status.as_str(),
        at
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends the running period of a link, if there is one.
pub async fn end(conn: &mut PgConnection, link_id: Uuid, at: DateTime<Utc>) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_status_periods SET ended_at = greatest(started_at, $2)
         WHERE link_id = $1 AND ended_at IS NULL",
        link_id,
        at
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends the running period of a link with its latest check.
pub async fn end_at_last_check(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_status_periods AS period
         SET ended_at = greatest(started_at, monitor.last_checked_at)
         FROM link_monitors AS monitor
         WHERE monitor.link_id = period.link_id AND period.link_id = $1
           AND period.ended_at IS NULL",
        link_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists the periods of a link that reach into the time after `from`, oldest first.
pub async fn list(
    conn: &mut PgConnection,
    link_id: Uuid,
    from: DateTime<Utc>,
) -> sqlx::Result<Vec<StatusPeriod>> {
    let rows = sqlx::query!(
        r#"SELECT period.status, started_at, ended_at,
                  extract(epoch FROM greatest(coalesce(ended_at, last_checked_at), started_at)
                      - started_at)::bigint AS "seconds!"
           FROM link_status_periods AS period
           JOIN link_monitors USING (link_id)
           WHERE link_id = $1 AND (ended_at IS NULL OR ended_at > $2)
           ORDER BY started_at, period.id"#,
        link_id,
        from
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(StatusPeriod {
                status: parse_stored(&row.status)?,
                started_at: row.started_at,
                ended_at: row.ended_at,
                seconds: row.seconds,
            })
        })
        .collect()
}
