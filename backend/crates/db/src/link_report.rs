//! Figures of all links over a range of time, for comparing them.

use chrono::{DateTime, Utc};
use domain::{
    monitoring::{LinkReportRow, LinkTotals, ReportSort, StatusTimes, Tally},
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists links that were checked since `from`, the worst first, and counts how
/// many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    from: DateTime<Utc>,
    sort: ReportSort,
    project_id: Option<Uuid>,
    visible_to: Option<Uuid>,
    page: PageRequest,
) -> sqlx::Result<(Vec<LinkReportRow>, i64)> {
    let rows = sqlx::query!(
        r#"WITH checks AS (
               SELECT link_id, sum(checks) AS checks, sum(failed_checks) AS failed_checks,
                      sum(sent) AS sent, sum(received) AS received,
                      sum(latency_sum_ms) AS latency_sum_ms, min(min_ms) AS min_ms,
                      max(max_ms) AS max_ms, sum(jitter_sum_ms) AS jitter_sum_ms,
                      sum(jitter_checks) AS jitter_checks
               FROM link_check_slots WHERE slot_start >= $1 GROUP BY link_id
           ), periods AS (
               SELECT link_id, period.status,
                      greatest(0, extract(epoch FROM coalesce(ended_at, last_checked_at)
                          - greatest(started_at, $1)))::bigint AS seconds
               FROM link_status_periods AS period JOIN link_monitors USING (link_id)
               WHERE ended_at IS NULL OR ended_at > $1
           ), times AS (
               SELECT link_id, sum(seconds)::bigint AS monitored,
                      coalesce(sum(seconds) FILTER (WHERE status = 'down'), 0)::bigint AS down,
                      coalesce(sum(seconds) FILTER (WHERE status = 'weak'), 0)::bigint AS weak,
                      count(*) FILTER (WHERE status = 'down') AS outages,
                      coalesce(max(seconds) FILTER (WHERE status = 'down'), 0) AS longest
               FROM periods GROUP BY link_id
           )
           SELECT links.id, links.code, isps.name AS isp_name, roles.label AS "role_name?",
                  locations.name AS location_name, projects.name AS project_name,
                  checks AS "checks!", failed_checks AS "failed_checks!", sent AS "sent!",
                  received AS "received!", latency_sum_ms AS "latency_sum_ms!", min_ms, max_ms,
                  jitter_sum_ms AS "jitter_sum_ms!", jitter_checks AS "jitter_checks!",
                  coalesce(monitored, 0) AS "monitored!", coalesce(down, 0) AS "down!",
                  coalesce(weak, 0) AS "weak!", coalesce(outages, 0) AS "outages!",
                  coalesce(longest, 0) AS "longest!", count(*) OVER () AS "total!"
           FROM checks
           JOIN links ON links.id = checks.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN times ON times.link_id = links.id
           WHERE ($3::uuid IS NULL OR locations.project_id = $3)
             AND ($4::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_projects
                  WHERE user_id = $4 AND project_id = locations.project_id))
           ORDER BY CASE $2
                        WHEN 'outages' THEN outages::double precision
                        WHEN 'latency' THEN latency_sum_ms / nullif(received, 0)
                        WHEN 'loss' THEN (sent - received)::double precision / nullif(sent, 0)
                        ELSE down::double precision / nullif(monitored, 0)
                    END DESC NULLS LAST,
                    lower(projects.name), lower(locations.name), links.code
           LIMIT $5 OFFSET $6"#,
        from,
        sort.as_str(),
        project_id,
        visible_to,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let links = rows
        .into_iter()
        .map(|row| {
            let checks = Tally {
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
            let times = StatusTimes {
                monitored_seconds: row.monitored,
                down_seconds: row.down,
                weak_seconds: row.weak,
                outages: row.outages,
                longest_outage_seconds: row.longest,
            };
            LinkReportRow {
                link_id: row.id,
                code: row.code,
                isp_name: row.isp_name,
                role_name: row.role_name,
                location_name: row.location_name,
                project_name: row.project_name,
                totals: LinkTotals::new(&checks, &times),
            }
        })
        .collect();
    Ok((links, total))
}
