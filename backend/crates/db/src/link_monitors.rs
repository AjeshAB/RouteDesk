//! The `link_monitors` table and the `link_monitoring` view: settings and the
//! latest status of every link.

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use domain::{
    alerts::AlertTarget,
    fields::Details,
    monitoring::{
        LinkStatus, LiveSort, MonitorFilter, MonitorInput, MonitorState, MonitorSummary,
        MonitorTarget, MonitoredLink, MonitoringStatus, RecentCheck, Streak, first_static_address,
    },
    shared::PageRequest,
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::{link_tickets::TicketColumns, stored::parse_stored};

/// What is set for a link, and where it stands.
#[derive(Debug, Clone)]
pub struct LinkMonitor {
    /// What is set.
    pub settings: MonitorInput,
    /// Address that is pinged, if any is known.
    pub address: Option<IpAddr>,
    /// Its status. Empty before the first check.
    pub status: Option<LinkStatus>,
    /// Since when.
    pub status_since: Option<DateTime<Utc>>,
    /// When it was last checked.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// When it last answered.
    pub last_replied_at: Option<DateTime<Utc>>,
}

/// Picks the address to ping: the one that was set, or the first static one.
pub(crate) fn pinged_address(own: Option<&str>, static_ipv4: Option<&str>) -> Option<IpAddr> {
    match own {
        Some(own) => own.parse().ok(),
        None => first_static_address(static_ipv4?),
    }
}

/// Lets one copy of the program check links at a time. Returns `false` if another
/// one is busy. Lasts until the transaction ends.
pub async fn try_lock(conn: &mut PgConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtext('routedesk monitoring')) AS "is_free!""#
    )
    .fetch_one(conn)
    .await
}

/// Lists the links that have to be checked.
pub async fn targets(conn: &mut PgConnection) -> sqlx::Result<Vec<MonitorTarget>> {
    let rows = sqlx::query!(
        r#"SELECT links.id, links.location_id, locations.project_id, own_address AS "own_address?",
                  static_ipv4 AS "static_ipv4?", links.details AS "details: Json<Details>"
           FROM link_monitoring
           JOIN links ON links.id = link_monitoring.link_id
           JOIN locations ON locations.id = links.location_id
           WHERE link_monitoring.status <> 'unmonitored'
           ORDER BY links.id"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            Some(MonitorTarget {
                target: AlertTarget {
                    project_id: Some(row.project_id),
                    location_id: Some(row.location_id),
                    link_id: Some(row.id),
                },
                link_id: row.id,
                address: pinged_address(row.own_address.as_deref(), row.static_ipv4.as_deref())?,
                details: row.details.0,
            })
        })
        .collect())
}

/// Lists links with a status that are not among those to check any more.
pub async fn leftovers(conn: &mut PgConnection, checked: &[Uuid]) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT link_id FROM link_monitors
         WHERE streak_count > 0 AND NOT link_id = ANY ($1)",
        checked
    )
    .fetch_all(conn)
    .await
}

/// Forgets where a link stands, because it is not checked any more.
pub async fn clear_state(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_monitors
         SET status = NULL, status_since = NULL, streak_result = NULL, streak_count = 0,
             streak_since = NULL
         WHERE link_id = $1",
        link_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Loads where a link stands and keeps others from changing it. `None` if the
/// link is gone or was switched off in the meantime.
pub async fn lock_state(
    conn: &mut PgConnection,
    link_id: Uuid,
) -> sqlx::Result<Option<MonitorState>> {
    sqlx::query!(
        "INSERT INTO link_monitors (link_id) SELECT id FROM links WHERE id = $1
         ON CONFLICT DO NOTHING",
        link_id
    )
    .execute(&mut *conn)
    .await?;
    let row = sqlx::query!(
        "SELECT status, status_since, streak_result, streak_count, streak_since, last_checked_at
         FROM link_monitors WHERE link_id = $1 AND is_on FOR UPDATE",
        link_id
    )
    .fetch_optional(conn)
    .await?;
    let Some(row) = row else { return Ok(None) };
    let streak = match (row.streak_result, row.streak_since) {
        (Some(result), Some(since)) => Some(Streak {
            result: parse_stored(&result)?,
            count: u32::try_from(row.streak_count).unwrap_or_default(),
            since,
        }),
        _ => None,
    };
    Ok(Some(MonitorState {
        status: row.status.as_deref().map(parse_stored).transpose()?,
        status_since: row.status_since,
        streak,
        last_checked_at: row.last_checked_at,
    }))
}

/// Stores where a link stands after a check.
pub async fn set_state(
    conn: &mut PgConnection,
    link_id: Uuid,
    state: &MonitorState,
    has_replied: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE link_monitors
         SET status = $2, status_since = $3, streak_result = $4, streak_count = $5,
             streak_since = $6, last_checked_at = $7,
             last_replied_at = CASE WHEN $8 THEN $7 ELSE last_replied_at END
         WHERE link_id = $1",
        link_id,
        state.status.map(LinkStatus::as_str),
        state.status_since,
        state.streak.map(|streak| streak.result.as_str()),
        state
            .streak
            .map_or(0, |streak| i32::try_from(streak.count).unwrap_or(i32::MAX)),
        state.streak.map(|streak| streak.since),
        state.last_checked_at,
        has_replied
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores what people set for a link.
pub async fn set_settings(
    conn: &mut PgConnection,
    link_id: Uuid,
    settings: &MonitorInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_monitors (link_id, is_on, address) VALUES ($1, $2, $3::text::inet)
         ON CONFLICT (link_id) DO UPDATE SET is_on = $2, address = $3::text::inet",
        link_id,
        settings.is_on,
        settings.address
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Loads how a link is monitored. The caller has checked that it exists.
pub async fn find(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<LinkMonitor> {
    let row = sqlx::query!(
        r#"SELECT is_on AS "is_on!", own_address AS "own_address?", static_ipv4 AS "static_ipv4?",
                  status AS "status!", status_since AS "status_since?",
                  last_checked_at AS "last_checked_at?", last_replied_at AS "last_replied_at?"
           FROM link_monitoring WHERE link_id = $1"#,
        link_id
    )
    .fetch_one(conn)
    .await?;
    Ok(LinkMonitor {
        address: pinged_address(row.own_address.as_deref(), row.static_ipv4.as_deref()),
        // "Waiting" and "unmonitored" are not stored statuses.
        status: row.status.parse().ok(),
        status_since: row.status_since,
        last_checked_at: row.last_checked_at,
        last_replied_at: row.last_replied_at,
        settings: MonitorInput {
            is_on: row.is_on,
            address: row.own_address,
        },
    })
}

/// Lists links with their latest checks, and counts how many there are on all
/// pages. Leaves out tickets unless `with_tickets`, for people who may not see
/// them.
pub async fn list(
    conn: &mut PgConnection,
    filter: &MonitorFilter,
    status: Option<MonitoringStatus>,
    sort: LiveSort,
    with_tickets: bool,
    page: PageRequest,
) -> sqlx::Result<(Vec<MonitoredLink>, i64)> {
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
                         WHERE link_id = links.id AND monitoring.status <> 'unmonitored'
                         ORDER BY checked_at DESC LIMIT 30) AS latest)
                      AS "recent!: Json<Vec<(DateTime<Utc>, Option<f32>, f32)>>",
                  ticket.id AS "ticket_id?", ticket.code AS "ticket_code?",
                  ticket.subject AS "ticket_subject?", ticket.status_name AS "ticket_status?",
                  ticket.status_colour AS "ticket_colour?",
                  ticket.priority_id AS "ticket_priority_id?",
                  ticket.priority_name AS "ticket_priority?",
                  ticket.priority_colour AS "ticket_priority_colour?",
                  ticket.total AS "ticket_total?",
                  count(*) OVER () AS "total!"
           FROM link_monitoring AS monitoring
           JOIN links ON links.id = monitoring.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN link_checks AS latest ON latest.link_id = links.id
                AND latest.checked_at = last_checked_at AND monitoring.status <> 'unmonitored'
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
               WHERE $13 AND tickets.link_id = links.id AND tickets.resolved_at IS NULL
                 AND tickets.merged_into_id IS NULL
               ORDER BY tickets.link_down_since IS NOT NULL DESC, tickets.created_at DESC
               LIMIT 1) AS ticket ON TRUE
           WHERE links.stage NOT IN ('terminated', 'not_feasible')
             AND links.id IN (SELECT find_monitored_links($1, $2, $3, $4, $5, $6, $7, $8))
             AND ($9::text IS NULL OR monitoring.status = $9)
           ORDER BY CASE WHEN $10 = 'problems' THEN
                        array_position(ARRAY['down', 'weak', 'up', 'waiting', 'unmonitored'],
                                       monitoring.status) END,
                    -- The newest problem first. Links that work are listed by place.
                    CASE WHEN $10 = 'problems' AND monitoring.status IN ('down', 'weak')
                         THEN monitoring.status_since END DESC,
                    CASE WHEN $10 = 'duration' AND monitoring.status <> 'unmonitored'
                         THEN monitoring.status_since END NULLS LAST,
                    CASE $10 WHEN 'latency' THEN latest.avg_ms
                             WHEN 'loss' THEN (latest.sent - latest.received)::real / latest.sent
                    END DESC NULLS LAST,
                    lower(projects.name), lower(locations.name), links.code
           LIMIT $11 OFFSET $12"#,
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.role_id,
        filter.connection_type_id,
        filter.region,
        filter.visible_to,
        status.map(MonitoringStatus::as_str),
        sort.as_str(),
        page.limit(),
        page.offset(),
        with_tickets
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let links = rows
        .into_iter()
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
            Ok(MonitoredLink {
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
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok((links, total))
}

/// Counts links by status. `longest_gap_minutes` is how long checks may be late.
pub async fn summary(
    conn: &mut PgConnection,
    filter: &MonitorFilter,
    longest_gap_minutes: i64,
) -> sqlx::Result<MonitorSummary> {
    let row = sqlx::query!(
        r#"SELECT count(*) FILTER (WHERE monitoring.status = 'down') AS "down!",
                  count(*) FILTER (WHERE monitoring.status = 'weak') AS "weak!",
                  count(*) FILTER (WHERE monitoring.status = 'up') AS "up!",
                  count(*) FILTER (WHERE monitoring.status = 'waiting') AS "waiting!",
                  count(*) FILTER (WHERE monitoring.status = 'unmonitored') AS "unmonitored!",
                  max(last_checked_at) FILTER (WHERE monitoring.status <> 'unmonitored')
                      AS last_checked_at,
                  coalesce(max(last_checked_at) FILTER (WHERE monitoring.status <> 'unmonitored')
                      < now() - make_interval(mins => $9::bigint::integer), TRUE) AS "is_late!"
           FROM link_monitoring AS monitoring
           JOIN links ON links.id = monitoring.link_id
           WHERE links.stage NOT IN ('terminated', 'not_feasible')
             AND links.id IN (SELECT find_monitored_links($1, $2, $3, $4, $5, $6, $7, $8))"#,
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.role_id,
        filter.connection_type_id,
        filter.region,
        filter.visible_to,
        longest_gap_minutes
    )
    .fetch_one(conn)
    .await?;
    let to_check = row.down + row.weak + row.up + row.waiting;
    Ok(MonitorSummary {
        down: row.down,
        weak: row.weak,
        up: row.up,
        waiting: row.waiting,
        unmonitored: row.unmonitored,
        last_checked_at: row.last_checked_at,
        is_stopped: to_check > 0 && row.is_late,
    })
}
