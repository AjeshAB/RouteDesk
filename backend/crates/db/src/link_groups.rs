//! Monitored links added up by project, location or provider.

use chrono::{DateTime, Utc};
use domain::{
    monitoring::{
        GroupBy, GroupSort, LinkGroup, LinkTotals, MonitorFilter, MonitoringStatus, StatusTimes,
        Tally,
    },
    shared::PageRequest,
};
use sqlx::PgConnection;

/// Lists groups of links with their status now and their figures since `from`, and
/// counts how many groups there are on all pages. With a status, only groups with
/// at least one such link are listed, but still with all their links.
pub async fn list(
    conn: &mut PgConnection,
    by: GroupBy,
    from: DateTime<Utc>,
    filter: &MonitorFilter,
    status: Option<MonitoringStatus>,
    sort: GroupSort,
    page: PageRequest,
) -> sqlx::Result<(Vec<LinkGroup>, i64)> {
    let rows = sqlx::query!(
        r#"WITH found AS (
               SELECT find_monitored_links($1, $2, $3, $4, $5, $6, $7, $8) AS link_id
           ), totals AS (
               SELECT CASE $9 WHEN 'project' THEN projects.id WHEN 'isp' THEN isps.id
                              ELSE locations.id END AS id,
                      min(CASE $9 WHEN 'project' THEN projects.name WHEN 'isp' THEN isps.name
                                  ELSE locations.name END) AS name,
                      CASE WHEN $9 = 'location' THEN min(projects.name) END AS project_name,
                      count(DISTINCT locations.id) AS locations,
                      count(*) FILTER (WHERE monitoring.status = 'down') AS down_now,
                      count(*) FILTER (WHERE monitoring.status = 'weak') AS weak_now,
                      count(*) FILTER (WHERE monitoring.status = 'up') AS up_now,
                      count(*) FILTER (WHERE monitoring.status = 'waiting') AS waiting_now,
                      count(*) FILTER (WHERE monitoring.status = 'unmonitored')
                          AS unmonitored_now,
                      count(*) FILTER (WHERE monitoring.status = $10) AS with_status,
                      coalesce(sum(checks), 0)::bigint AS checks,
                      coalesce(sum(failed_checks), 0)::bigint AS failed_checks,
                      coalesce(sum(sent), 0)::bigint AS sent,
                      coalesce(sum(received), 0)::bigint AS received,
                      coalesce(sum(latency_sum_ms), 0) AS latency_sum_ms,
                      min(min_ms) AS min_ms, max(max_ms) AS max_ms,
                      coalesce(sum(jitter_sum_ms), 0) AS jitter_sum_ms,
                      coalesce(sum(jitter_checks), 0)::bigint AS jitter_checks,
                      coalesce(sum(monitored), 0)::bigint AS monitored,
                      coalesce(sum(down), 0)::bigint AS down,
                      coalesce(sum(weak), 0)::bigint AS weak,
                      coalesce(sum(outages), 0)::bigint AS outages,
                      coalesce(max(longest), 0) AS longest
               FROM found
               JOIN links ON links.id = found.link_id
               JOIN link_monitoring AS monitoring ON monitoring.link_id = links.id
               JOIN locations ON locations.id = links.location_id
               JOIN projects ON projects.id = locations.project_id
               JOIN isps ON isps.id = links.isp_id
               LEFT JOIN link_figures($11, ARRAY(SELECT link_id FROM found)) AS figures
                    ON figures.link_id = links.id
               WHERE links.stage NOT IN ('terminated', 'not_feasible')
               GROUP BY 1
           )
           SELECT id AS "id!", name AS "name!", project_name, locations AS "locations!",
                  down_now AS "down_now!", weak_now AS "weak_now!", up_now AS "up_now!",
                  waiting_now AS "waiting_now!", unmonitored_now AS "unmonitored_now!",
                  checks AS "checks!", failed_checks AS "failed_checks!", sent AS "sent!",
                  received AS "received!", latency_sum_ms AS "latency_sum_ms!", min_ms, max_ms,
                  jitter_sum_ms AS "jitter_sum_ms!", jitter_checks AS "jitter_checks!",
                  monitored AS "monitored!", down AS "down!", weak AS "weak!",
                  outages AS "outages!", longest AS "longest!", count(*) OVER () AS "total!"
           FROM totals
           WHERE $10::text IS NULL OR with_status > 0
           ORDER BY CASE $12
                        WHEN 'problems' THEN down_now::double precision
                        WHEN 'uptime' THEN down::double precision / nullif(monitored, 0)
                        WHEN 'outages' THEN outages::double precision
                        WHEN 'latency' THEN latency_sum_ms / nullif(received, 0)
                        WHEN 'loss' THEN (sent - received)::double precision / nullif(sent, 0)
                    END DESC NULLS LAST,
                    CASE WHEN $12 = 'problems' THEN weak_now END DESC,
                    lower(name), lower(project_name), id
           LIMIT $13 OFFSET $14"#,
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.role_id,
        filter.connection_type_id,
        filter.region,
        filter.visible_to,
        by.as_str(),
        status.map(MonitoringStatus::as_str),
        from,
        sort.as_str(),
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let groups = rows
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
            LinkGroup {
                id: row.id,
                name: row.name,
                project_name: row.project_name,
                locations: row.locations,
                down: row.down_now,
                weak: row.weak_now,
                up: row.up_now,
                waiting: row.waiting_now,
                unmonitored: row.unmonitored_now,
                totals: LinkTotals::new(&checks, &times),
            }
        })
        .collect();
    Ok((groups, total))
}
