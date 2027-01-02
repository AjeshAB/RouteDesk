//! The links that the NOC wall shows: those that are down or weak, with their
//! location and the open ticket about them.

use chrono::{DateTime, Utc};
use domain::{
    monitoring::{MonitorFilter, MonitoredLink, RecentCheck},
    noc_wall::{WallLink, WallSort, WallStatus},
};
use sqlx::{PgConnection, types::Json};

use crate::{link_monitors::pinged_address, link_tickets::TicketColumns, stored::parse_stored};

/// Lists the links that are down or weak, down ones first, at most `limit`.
/// Leaves out tickets unless `with_tickets`, for people who may not see them.
pub async fn list(
    conn: &mut PgConnection,
    filter: &MonitorFilter,
    status: Option<WallStatus>,
    sort: WallSort,
    with_tickets: bool,
    limit: i64,
) -> sqlx::Result<Vec<WallLink>> {
    let rows = sqlx::query!(
        r#"SELECT links.id, links.code, isps.name AS isp_name, roles.label AS "role_name?",
                  locations.project_id, projects.name AS project_name, links.location_id,
                  locations.name AS location_name, monitoring.status AS "status!",
                  monitoring.status_since AS "status_since?", own_address AS "own_address?",
                  static_ipv4 AS "static_ipv4?", last_checked_at AS "last_checked_at?",
                  last_replied_at AS "last_replied_at?",
                  (SELECT coalesce(jsonb_agg(jsonb_build_array(checked_at, avg_ms,
                              (sent - received) * 100.0 / greatest(sent, 1))
                              ORDER BY checked_at), '[]')
                   FROM (SELECT checked_at, avg_ms, sent, received FROM link_checks
                         WHERE link_id = links.id
                         ORDER BY checked_at DESC LIMIT 30) AS latest)
                      AS "recent!: Json<Vec<(DateTime<Utc>, Option<f32>, f32)>>",
                  -- Another link at the location works, even if badly.
                  EXISTS (SELECT 1 FROM link_monitoring AS other
                          JOIN links AS other_link ON other_link.id = other.link_id
                          WHERE other_link.location_id = links.location_id
                            AND other_link.id <> links.id
                            AND other_link.stage NOT IN ('terminated', 'not_feasible')
                            AND other.status IN ('up', 'weak')) AS "location_works!",
                  ticket.id AS "ticket_id?", ticket.code AS "ticket_code?",
                  ticket.subject AS "ticket_subject?", ticket.status_name AS "ticket_status?",
                  ticket.status_colour AS "ticket_colour?",
                  ticket.priority_id AS "ticket_priority_id?",
                  ticket.priority_name AS "ticket_priority?",
                  ticket.priority_colour AS "ticket_priority_colour?",
                  ticket.total AS "ticket_total?"
           FROM link_monitoring AS monitoring
           JOIN links ON links.id = monitoring.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           -- The ticket about this outage first, then the newest open one. The
           -- count is taken before the limit, so it covers all open ones.
           LEFT JOIN LATERAL (
               SELECT tickets.id, tickets.code, tickets.subject,
                      ticket_statuses.name AS status_name, ticket_statuses.colour AS status_colour,
                      tickets.priority_id, ticket_priorities.name AS priority_name,
                      ticket_priorities.colour AS priority_colour, count(*) OVER () AS total
               FROM tickets
               JOIN ticket_statuses ON ticket_statuses.id = tickets.status_id
               JOIN ticket_priorities ON ticket_priorities.id = tickets.priority_id
               WHERE $9 AND tickets.link_id = links.id AND tickets.resolved_at IS NULL
                 AND tickets.merged_into_id IS NULL
               ORDER BY tickets.link_down_since IS NOT NULL DESC, tickets.created_at DESC
               LIMIT 1) AS ticket ON TRUE
           WHERE links.stage NOT IN ('terminated', 'not_feasible')
             AND links.id IN (SELECT find_monitored_links($1, $2, $3, $4, $5, $6, $7, NULL))
             AND monitoring.status IN ('down', 'weak')
             AND ($8::text IS NULL OR monitoring.status = $8)
           ORDER BY monitoring.status = 'weak',
                    CASE WHEN $10 = 'longest' THEN monitoring.status_since END,
                    CASE WHEN $10 = 'newest' THEN monitoring.status_since END DESC,
                    lower(projects.name), lower(locations.name), links.code
           LIMIT $11"#,
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.role_id,
        filter.connection_type_id,
        filter.region,
        status.map(WallStatus::as_str),
        with_tickets,
        sort.as_str(),
        limit
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            let address = pinged_address(row.own_address.as_deref(), row.static_ipv4.as_deref());
            let ticket = TicketColumns {
                id: row.ticket_id,
                code: row.ticket_code,
                subject: row.ticket_subject,
                status_name: row.ticket_status,
                status_colour: row.ticket_colour,
                priority_id: row.ticket_priority_id,
                priority_name: row.ticket_priority,
                priority_colour: row.ticket_priority_colour,
                total: row.ticket_total,
            }
            .into_ticket();
            Ok(WallLink {
                link: MonitoredLink {
                    link_id: row.id,
                    code: row.code,
                    isp_name: row.isp_name,
                    role_name: row.role_name,
                    project_id: row.project_id,
                    project_name: row.project_name,
                    location_id: row.location_id,
                    location_name: row.location_name,
                    status: parse_stored(&row.status)?,
                    status_since: row.status_since,
                    address: address.map(|address| address.to_string()),
                    last_checked_at: row.last_checked_at,
                    last_replied_at: row.last_replied_at,
                    recent: row
                        .recent
                        .0
                        .into_iter()
                        .map(|(checked_at, avg_ms, loss_percent)| RecentCheck {
                            checked_at,
                            avg_ms,
                            loss_percent,
                        })
                        .collect(),
                    ticket,
                },
                location_works: row.location_works,
            })
        })
        .collect()
}
