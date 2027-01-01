//! Links that are down, and the tickets about them.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// A link that needs a ticket.
pub struct LinkOutage {
    /// The link.
    pub link_id: Uuid,
    /// Since when it is down.
    pub since: DateTime<Utc>,
    /// The same as people there read it.
    pub local_since: String,
}

/// Lists links that have been down for so many minutes and have no ticket of the
/// given type: neither an open one, nor one that was closed during this outage.
pub async fn list_without_ticket(
    conn: &mut PgConnection,
    type_id: Uuid,
    minutes: i32,
) -> sqlx::Result<Vec<LinkOutage>> {
    sqlx::query_as!(
        LinkOutage,
        r#"SELECT monitoring.link_id AS "link_id!", monitoring.status_since AS "since!",
                  to_char(monitoring.status_since AT TIME ZONE countries.time_zone,
                          'FMDD Mon YYYY, FMHH12:MI AM') AS "local_since!"
           FROM link_monitoring AS monitoring
           JOIN links ON links.id = monitoring.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN countries ON countries.code = locations.country_code
           WHERE monitoring.status = 'down'
             AND monitoring.status_since <= now() - make_interval(mins => $2)
             AND NOT EXISTS (
                 SELECT 1 FROM tickets
                 WHERE tickets.link_id = monitoring.link_id AND tickets.type_id = $1
                   AND (tickets.resolved_at IS NULL
                        OR tickets.resolved_at >= monitoring.status_since))
           ORDER BY monitoring.status_since"#,
        type_id,
        minutes
    )
    .fetch_all(conn)
    .await
}

/// A ticket whose link went down or came back without the timeline saying so.
pub struct OutageNews {
    /// The ticket.
    pub ticket_id: Uuid,
    /// Since when its link is down. Empty if it works again.
    pub down_since: Option<DateTime<Utc>>,
    /// When it went down or came back, as people there read it.
    pub local_time: String,
}

/// Lists open tickets of the given type whose link changed.
pub async fn list_news(conn: &mut PgConnection, type_id: Uuid) -> sqlx::Result<Vec<OutageNews>> {
    sqlx::query_as!(
        OutageNews,
        r#"SELECT tickets.id AS ticket_id,
                  CASE monitoring.status WHEN 'down' THEN monitoring.status_since END
                      AS down_since,
                  to_char(coalesce(
                      CASE WHEN monitoring.status <> 'down' THEN
                          (SELECT max(ended_at) FROM link_status_periods AS period
                           WHERE period.link_id = tickets.link_id AND period.status = 'down') END,
                      monitoring.status_since) AT TIME ZONE countries.time_zone,
                      'FMDD Mon YYYY, FMHH12:MI AM') AS "local_time!"
           FROM tickets
           JOIN link_monitoring AS monitoring ON monitoring.link_id = tickets.link_id
           JOIN links ON links.id = tickets.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN countries ON countries.code = locations.country_code
           WHERE tickets.type_id = $1 AND tickets.resolved_at IS NULL
             AND (monitoring.status = 'down' AND tickets.link_down_since IS NULL
                  OR monitoring.status IN ('up', 'weak') AND tickets.link_down_since IS NOT NULL)"#,
        type_id
    )
    .fetch_all(conn)
    .await
}

/// Remembers what the timeline says about the link of a ticket.
pub async fn set_link_down_since(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    since: Option<DateTime<Utc>>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET link_down_since = $2 WHERE id = $1",
        ticket_id,
        since
    )
    .execute(conn)
    .await?;
    Ok(())
}
