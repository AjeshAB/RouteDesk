//! The `alerts` table, and the people who see an alert on screen.

use domain::{
    alerts::{Alert, AlertEvent, AlertTarget, NewAlert, OpenAlert},
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lets one copy of the program look for alerts at a time. Returns `false` if
/// another one is busy. Lasts until the transaction ends.
pub async fn try_lock(conn: &mut PgConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtext('routedesk alerts')) AS "is_free!""#
    )
    .fetch_one(conn)
    .await
}

/// Raises an alert, unless it was raised before. One that is true again is
/// opened again, without telling everybody anew.
pub async fn open(conn: &mut PgConnection, alert: &NewAlert) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO alerts (id, event, key, project_id, location_id, link_id, invoice_id,
                             time_zone, subject, message, ticket_id, user_ids)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         ON CONFLICT (key) DO UPDATE SET closed_at = NULL WHERE alerts.closed_at IS NOT NULL",
        Uuid::now_v7(),
        alert.event.as_str(),
        alert.key,
        alert.target.project_id,
        alert.target.location_id,
        alert.target.link_id,
        alert.invoice_id,
        alert.time_zone,
        alert.subject,
        alert.message,
        alert.ticket_id,
        &alert.user_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Closes the open alerts about these events that are not true any more.
pub async fn close_others(
    conn: &mut PgConnection,
    events: &[AlertEvent],
    true_keys: &[String],
) -> sqlx::Result<()> {
    let events: Vec<String> = events.iter().map(|it| it.as_str().to_owned()).collect();
    sqlx::query!(
        "UPDATE alerts SET closed_at = now()
         WHERE closed_at IS NULL AND event = ANY ($1) AND NOT key = ANY ($2)",
        &events,
        true_keys
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Closes messages to certain people that are over: everyone has read them, or
/// they are a week old. Nothing else tells when such a message is over.
pub async fn close_read(conn: &mut PgConnection, events: &[AlertEvent]) -> sqlx::Result<()> {
    let events: Vec<String> = events.iter().map(|it| it.as_str().to_owned()).collect();
    sqlx::query!(
        "UPDATE alerts SET closed_at = now()
         WHERE closed_at IS NULL AND event = ANY ($1) AND first_sent_at IS NOT NULL
           AND (opened_at < now() - interval '7 days'
                OR NOT EXISTS (SELECT 1 FROM alert_users
                               WHERE alert_id = alerts.id AND read_at IS NULL))",
        &events
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists the alerts that are true now, oldest first.
pub async fn list_open(conn: &mut PgConnection) -> sqlx::Result<Vec<OpenAlert>> {
    sqlx::query!(
        r#"SELECT id, event, project_id, location_id, link_id, invoice_id, ticket_id, user_ids,
                  subject, message, first_sent_at, last_sent_at, escalated_at, taken_at, now() AS "now!",
                  now() AT TIME ZONE time_zone AS "local_now!"
           FROM alerts WHERE closed_at IS NULL ORDER BY opened_at, id"#
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(OpenAlert {
            id: row.id,
            event: parse_stored(&row.event)?,
            target: AlertTarget {
                project_id: row.project_id,
                location_id: row.location_id,
                link_id: row.link_id,
            },
            invoice_id: row.invoice_id,
            ticket_id: row.ticket_id,
            user_ids: row.user_ids,
            subject: row.subject,
            message: row.message,
            first_sent_at: row.first_sent_at,
            last_sent_at: row.last_sent_at,
            escalated_at: row.escalated_at,
            is_taken: row.taken_at.is_some(),
            now: row.now,
            local_now: row.local_now,
        })
    })
    .collect()
}

/// Notes that people were told now.
pub async fn mark_sent(conn: &mut PgConnection, id: Uuid, is_escalation: bool) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE alerts
         SET first_sent_at = coalesce(first_sent_at, now()),
             last_sent_at = CASE WHEN $2 THEN last_sent_at ELSE now() END,
             escalated_at = CASE WHEN $2 THEN now() ELSE escalated_at END
         WHERE id = $1",
        id,
        is_escalation
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Puts an alert on people's screens. A reminder makes it unread again.
pub async fn show_to(
    conn: &mut PgConnection,
    alert_id: Uuid,
    user_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO alert_users (alert_id, user_id) SELECT $1, unnest($2::uuid[])
         ON CONFLICT (alert_id, user_id) DO UPDATE SET read_at = NULL",
        alert_id,
        user_ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists a person's alerts, newest first, and counts all of them.
pub async fn list_for_user(
    conn: &mut PgConnection,
    user_id: Uuid,
    only_open: bool,
    page: PageRequest,
) -> sqlx::Result<(Vec<Alert>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT alerts.id, event, project_id, location_id, link_id, invoice_id, ticket_id,
                  subject, message, read_at IS NOT NULL AS "is_read!", opened_at, closed_at, taken_at,
                  users.full_name AS "taken_by_name?", count(*) OVER () AS "matches!"
           FROM alert_users
           JOIN alerts ON alerts.id = alert_users.alert_id
           LEFT JOIN users ON users.id = alerts.taken_by
           WHERE alert_users.user_id = $1 AND (NOT $2 OR closed_at IS NULL)
           ORDER BY opened_at DESC, alerts.id DESC LIMIT $3 OFFSET $4"#,
        user_id,
        only_open,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.matches);
    let alerts = rows
        .into_iter()
        .map(|row| {
            Ok(Alert {
                id: row.id,
                event: parse_stored(&row.event)?,
                project_id: row.project_id,
                location_id: row.location_id,
                link_id: row.link_id,
                invoice_id: row.invoice_id,
                ticket_id: row.ticket_id,
                subject: row.subject,
                message: row.message,
                is_read: row.is_read,
                opened_at: row.opened_at,
                closed_at: row.closed_at,
                taken_by_name: row.taken_by_name,
                taken_at: row.taken_at,
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok((alerts, total))
}

/// Counts a person's alerts that are still true and that they have not seen.
pub async fn count_unread(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM alert_users
           JOIN alerts ON alerts.id = alert_users.alert_id
           WHERE user_id = $1 AND read_at IS NULL AND closed_at IS NULL"#,
        user_id
    )
    .fetch_one(conn)
    .await
}

/// Marks a person's alerts as seen.
pub async fn mark_read(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE alert_users SET read_at = now() WHERE user_id = $1 AND read_at IS NULL",
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that a person takes care of an alert that they were told about. Returns
/// `false` if there is no such alert. The first person stays.
pub async fn take(conn: &mut PgConnection, id: Uuid, user_id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE alerts
         SET taken_by = CASE WHEN taken_at IS NULL THEN $2 ELSE taken_by END,
             taken_at = coalesce(taken_at, now())
         WHERE id = $1
           AND EXISTS (SELECT 1 FROM alert_users WHERE alert_id = $1 AND user_id = $2)",
        id,
        user_id
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() > 0)
}
