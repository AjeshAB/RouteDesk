//! Figures of all links over a range of time, for comparing them.

use chrono::{DateTime, Utc};
use domain::{
    monitoring::{LinkReportRow, LinkTotals, MonitorFilter, ReportSort, StatusTimes, Tally},
    shared::PageRequest,
};
use sqlx::PgConnection;

/// Lists links that were checked since `from`, the worst first, and counts how
/// many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    from: DateTime<Utc>,
    sort: ReportSort,
    filter: &MonitorFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<LinkReportRow>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT links.id, links.code, isps.name AS isp_name, roles.label AS "role_name?",
                  locations.name AS location_name, projects.name AS project_name,
                  checks AS "checks!", failed_checks AS "failed_checks!", sent AS "sent!",
                  received AS "received!", latency_sum_ms AS "latency_sum_ms!", min_ms, max_ms,
                  jitter_sum_ms AS "jitter_sum_ms!", jitter_checks AS "jitter_checks!",
                  monitored AS "monitored!", down AS "down!", weak AS "weak!",
                  outages AS "outages!", longest AS "longest!", count(*) OVER () AS "total!"
           FROM link_figures($1, ARRAY(
                SELECT find_monitored_links($3, $4, $5, $6, $7, $8, $9, $10))) AS figures
           JOIN links ON links.id = figures.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           ORDER BY CASE $2
                        WHEN 'outages' THEN outages::double precision
                        WHEN 'latency' THEN latency_sum_ms / nullif(received, 0)
                        WHEN 'loss' THEN (sent - received)::double precision / nullif(sent, 0)
                        ELSE down::double precision / nullif(monitored, 0)
                    END DESC NULLS LAST,
                    lower(projects.name), lower(locations.name), links.code
           LIMIT $11 OFFSET $12"#,
        from,
        sort.as_str(),
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.role_id,
        filter.connection_type_id,
        filter.region,
        filter.visible_to,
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
