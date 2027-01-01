//! What alerts have to know about tickets.

use chrono::{DateTime, Utc};
use domain::alerts::{AlertTarget, AlertWords, TicketAlert, TicketFact};
use sqlx::PgConnection;
use uuid::Uuid;

/// Loads the names of one ticket for a message about it.
pub async fn find(conn: &mut PgConnection, ticket_id: Uuid) -> sqlx::Result<Option<TicketAlert>> {
    let found = select(conn, Some(ticket_id)).await?;
    Ok(found.into_iter().next().map(|fact| fact.alert))
}

/// Lists tickets that are not done and whose customer waits for an answer, or
/// whose time is nearly or wholly used up.
pub async fn list_urgent(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketFact>> {
    select(conn, None).await
}

async fn select(conn: &mut PgConnection, ticket_id: Option<Uuid>) -> sqlx::Result<Vec<TicketFact>> {
    let rows = sqlx::query!(
        r#"SELECT tickets.id, tickets.code, tickets.subject, tickets.project_id,
                  tickets.location_id, tickets.link_id, projects.name AS "project?",
                  locations.name AS "location?", links.code AS "link?", isps.name AS "isp?",
                  place.time_zone AS "time_zone!",
                  (extract(epoch FROM (now() AT TIME ZONE place.time_zone)
                      - (now() AT TIME ZONE 'UTC')) / 60)::integer AS "utc_offset_minutes!",
                  CASE WHEN tickets.awaits_reply THEN coalesce(
                      (SELECT max(created_at) FROM ticket_entries
                       WHERE ticket_id = tickets.id AND is_from_customer),
                      tickets.created_at) END AS waits_since,
                  clock_started_at IS NOT NULL AS "is_running!",
                  first_replied_at, first_reply_warn_at, first_reply_due_at,
                  resolution_warn_at, resolution_due_at
           FROM tickets
           LEFT JOIN projects ON projects.id = tickets.project_id
           LEFT JOIN locations ON locations.id = tickets.location_id
           LEFT JOIN links ON links.id = tickets.link_id
           LEFT JOIN isps ON isps.id = links.isp_id
           LEFT JOIN countries ON countries.code = locations.country_code
           -- Without a location, the time at the office has to do.
           CROSS JOIN LATERAL (SELECT coalesce(countries.time_zone,
               (SELECT time_zone FROM work_calendars ORDER BY created_at, name LIMIT 1),
               'UTC') AS time_zone) AS place
           WHERE tickets.id = $1
              OR $1::uuid IS NULL AND tickets.resolved_at IS NULL
                 AND (tickets.awaits_reply OR tickets.time_state IN ('soon', 'late'))"#,
        ticket_id
    )
    .fetch_all(conn)
    .await?;
    let both = |warn_at: Option<DateTime<Utc>>, due_at: Option<DateTime<Utc>>| warn_at.zip(due_at);
    Ok(rows
        .into_iter()
        .map(|row| TicketFact {
            alert: TicketAlert {
                ticket_id: row.id,
                target: AlertTarget {
                    project_id: row.project_id,
                    location_id: row.location_id,
                    link_id: row.link_id,
                },
                time_zone: row.time_zone,
                words: AlertWords {
                    project: row.project.unwrap_or_default(),
                    location: row.location.unwrap_or_default(),
                    link: row.link.unwrap_or_default(),
                    isp: row.isp.unwrap_or_default(),
                    ticket: format!("{} {}", row.code, row.subject),
                    ..AlertWords::default()
                },
            },
            waits_since: row.waits_since,
            first_reply: both(row.first_reply_warn_at, row.first_reply_due_at)
                .filter(|_| row.is_running && row.first_replied_at.is_none()),
            resolution: both(row.resolution_warn_at, row.resolution_due_at)
                .filter(|_| row.is_running),
            utc_offset_minutes: row.utc_offset_minutes,
        })
        .collect())
}
