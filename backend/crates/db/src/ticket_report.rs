//! Counting tickets for reports. A ticket that was merged into another one is the
//! same work, so it does not count.

use domain::email_reports::{MemberTickets, OpenTicket, ReportPeriod, TeamTickets, TicketCounts};
use sqlx::PgConnection;
use uuid::Uuid;

/// Which tickets and days a report is about.
#[derive(Debug, Clone, Copy)]
pub struct TicketReportScope<'a> {
    /// Only tickets of this team.
    pub team_id: Option<Uuid>,
    /// The days it looks back on.
    pub period: ReportPeriod,
    /// Where those days begin and end.
    pub time_zone: &'a str,
}

/// Counts tickets by team, by name and with those of no team last. Teams without
/// anything to count are left out.
pub async fn count_by_team(
    conn: &mut PgConnection,
    scope: TicketReportScope<'_>,
) -> sqlx::Result<Vec<TeamTickets>> {
    let rows = sqlx::query!(
        r#"WITH period AS (
               SELECT $2::date::timestamp AT TIME ZONE $4::text AS starts_at,
                      ($3::date + 1)::timestamp AT TIME ZONE $4::text AS ends_at
           ), known AS (
               SELECT tickets.team_id, tickets.resolved_at IS NULL AS is_left,
                      ticket_statuses.status_group = 'paused' AS is_paused,
                      tickets.time_state = 'late' AS is_late,
                      tickets.created_at >= starts_at AND tickets.created_at < ends_at
                          AS is_raised,
                      coalesce(tickets.resolved_at >= starts_at
                               AND tickets.resolved_at < ends_at, FALSE) AS is_closed,
                      tickets.resolution_due_at IS NOT NULL AS has_target,
                      tickets.resolved_at <= tickets.resolution_due_at AS is_on_time,
                      NOT EXISTS (SELECT 1 FROM ticket_assignees
                                  WHERE ticket_id = tickets.id) AS is_free
               FROM tickets
               JOIN ticket_statuses ON ticket_statuses.id = tickets.status_id
               CROSS JOIN period
               WHERE tickets.merged_into_id IS NULL
                 AND ($1::uuid IS NULL OR tickets.team_id = $1)
           )
           SELECT teams.name AS "name?",
                  count(*) FILTER (WHERE is_raised) AS "raised!",
                  count(*) FILTER (WHERE is_closed) AS "closed!",
                  count(*) FILTER (WHERE is_closed AND has_target) AS "closed_with_target!",
                  count(*) FILTER (WHERE is_closed AND is_on_time) AS "closed_on_time!",
                  count(*) FILTER (WHERE is_left AND NOT is_paused) AS "open!",
                  count(*) FILTER (WHERE is_left AND is_paused) AS "paused!",
                  count(*) FILTER (WHERE is_left AND is_late) AS "late!",
                  count(*) FILTER (WHERE is_left AND is_free) AS "unassigned!"
           FROM known LEFT JOIN teams ON teams.id = known.team_id
           WHERE is_raised OR is_closed OR is_left
           GROUP BY teams.id, teams.name
           ORDER BY lower(teams.name) NULLS LAST"#,
        scope.team_id,
        scope.period.from,
        scope.period.to,
        scope.time_zone
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TeamTickets {
            name: row.name,
            counts: TicketCounts {
                raised: row.raised,
                closed: row.closed,
                closed_with_target: row.closed_with_target,
                closed_on_time: row.closed_on_time,
                open: row.open,
                paused: row.paused,
                late: row.late,
                unassigned: row.unassigned,
            },
        })
        .collect())
}

/// Counts tickets by person: everyone in the team, or in any team, and everyone else
/// who works on these tickets.
pub async fn count_by_member(
    conn: &mut PgConnection,
    scope: TicketReportScope<'_>,
) -> sqlx::Result<Vec<MemberTickets>> {
    sqlx::query_as!(
        MemberTickets,
        r#"WITH period AS (
               SELECT $2::date::timestamp AT TIME ZONE $4::text AS starts_at,
                      ($3::date + 1)::timestamp AT TIME ZONE $4::text AS ends_at
           ), assigned AS (
               SELECT ticket_assignees.user_id,
                      count(*) FILTER (WHERE tickets.resolved_at >= starts_at
                                         AND tickets.resolved_at < ends_at) AS closed,
                      count(*) FILTER (WHERE tickets.resolved_at IS NULL) AS not_done,
                      count(*) FILTER (WHERE tickets.resolved_at IS NULL
                                         AND tickets.time_state = 'late') AS late
               FROM tickets
               JOIN ticket_assignees ON ticket_assignees.ticket_id = tickets.id
               CROSS JOIN period
               WHERE tickets.merged_into_id IS NULL
                 AND ($1::uuid IS NULL OR tickets.team_id = $1)
               GROUP BY ticket_assignees.user_id
           ), written AS (
               SELECT ticket_entries.author_id AS user_id, count(*) AS entries
               FROM ticket_entries
               JOIN tickets ON tickets.id = ticket_entries.ticket_id
               CROSS JOIN period
               WHERE ticket_entries.created_at >= starts_at
                 AND ticket_entries.created_at < ends_at
                 AND NOT ticket_entries.is_from_customer AND ticket_entries.rule_name IS NULL
                 AND ($1::uuid IS NULL OR tickets.team_id = $1)
               GROUP BY ticket_entries.author_id
           )
           SELECT users.full_name AS name, coalesce(assigned.closed, 0) AS "closed!",
                  coalesce(written.entries, 0) AS "entries!",
                  coalesce(assigned.not_done, 0) AS "not_done!",
                  coalesce(assigned.late, 0) AS "late!"
           FROM users
           LEFT JOIN assigned ON assigned.user_id = users.id
           LEFT JOIN written ON written.user_id = users.id
           WHERE assigned.closed + assigned.not_done > 0 OR written.entries > 0
              OR users.is_active AND EXISTS (
                  SELECT 1 FROM team_members WHERE user_id = users.id
                    AND ($1::uuid IS NULL OR team_id = $1))
           ORDER BY lower(users.full_name), users.id"#,
        scope.team_id,
        scope.period.from,
        scope.period.to,
        scope.time_zone
    )
    .fetch_all(conn)
    .await
}

/// Lists the first tickets that are not done: late ones, then those with the least
/// time left, then the oldest.
pub async fn list_not_done(
    conn: &mut PgConnection,
    team_id: Option<Uuid>,
    limit: i64,
) -> sqlx::Result<Vec<OpenTicket>> {
    sqlx::query_as!(
        OpenTicket,
        r#"SELECT tickets.id, tickets.code, tickets.subject,
                  concat_ws(', ', projects.name, locations.name) AS "place!",
                  ticket_statuses.name AS status, ticket_priorities.name AS priority,
                  coalesce((SELECT string_agg(users.full_name, ', '
                                              ORDER BY lower(users.full_name), users.id)
                            FROM ticket_assignees
                            JOIN users ON users.id = ticket_assignees.user_id
                            WHERE ticket_id = tickets.id), '') AS "assignees!",
                  coalesce(tickets.time_state = 'late', FALSE) AS "is_late!",
                  extract(day FROM now() - tickets.created_at)::bigint AS "age_days!"
           FROM tickets
           JOIN ticket_statuses ON ticket_statuses.id = tickets.status_id
           JOIN ticket_priorities ON ticket_priorities.id = tickets.priority_id
           LEFT JOIN projects ON projects.id = tickets.project_id
           LEFT JOIN locations ON locations.id = tickets.location_id
           WHERE tickets.resolved_at IS NULL AND tickets.merged_into_id IS NULL
             AND ($1::uuid IS NULL OR tickets.team_id = $1)
           ORDER BY tickets.next_due_at NULLS LAST, tickets.created_at, tickets.id
           LIMIT $2"#,
        team_id,
        limit
    )
    .fetch_all(conn)
    .await
}
