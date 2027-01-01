//! What the dashboard of a customer shows. Every query takes the customer's user
//! id and leaves out projects that are not theirs.

use chrono::{DateTime, Utc};
use domain::{
    dashboard::{DashboardLink, DashboardSite, site_status},
    monitoring::{MonitoringStatus, StatusTimes, Tally},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{link_monitors::pinged_address, stored::parse_stored};

/// Checks and times of a link over a range.
#[derive(Debug, Clone, Copy)]
pub struct LinkFigures {
    /// The link.
    pub link_id: Uuid,
    /// Where it is.
    pub location_id: Uuid,
    /// Its checks.
    pub checks: Tally,
    /// Its time up, weak and down.
    pub times: StatusTimes,
}

/// Lists the sites of a customer that are not closed, with their links.
pub async fn sites(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<DashboardSite>> {
    let mut sites = find_sites(conn, user_id).await?;
    let ids: Vec<Uuid> = sites.iter().map(|site| site.id).collect();
    // Both lists are in the same order, so each link belongs to this site or to
    // a later one.
    let mut links = find_links(conn, &ids).await?.into_iter().peekable();
    for site in &mut sites {
        while let Some((_, link)) = links.next_if(|(location_id, _)| *location_id == site.id) {
            site.links.push(link);
        }
        let statuses: Vec<_> = site.links.iter().map(|link| link.status).collect();
        site.status = site_status(&statuses);
    }
    Ok(sites)
}

async fn find_sites(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<DashboardSite>> {
    let rows = sqlx::query!(
        r#"SELECT locations.id, locations.code, locations.name, projects.name AS project_name,
                  address, city, regions.name AS "region_name?", locations.country_code,
                  latitude, longitude
           FROM locations
           JOIN projects ON projects.id = locations.project_id
           JOIN user_projects ON user_projects.project_id = projects.id
                             AND user_projects.user_id = $1
           LEFT JOIN regions ON regions.country_code = locations.country_code
                            AND regions.code = locations.region_code
           WHERE locations.status <> 'closed'
           ORDER BY lower(projects.name), lower(locations.name), locations.id"#,
        user_id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DashboardSite {
            id: row.id,
            code: row.code,
            name: row.name,
            project_name: row.project_name,
            address: row.address,
            city: row.city,
            region_name: row.region_name,
            country_code: row.country_code,
            latitude: row.latitude,
            longitude: row.longitude,
            status: MonitoringStatus::Unmonitored,
            links: Vec::new(),
        })
        .collect())
}

/// Lists the links of these locations, in the order of the locations.
async fn find_links(
    conn: &mut PgConnection,
    location_ids: &[Uuid],
) -> sqlx::Result<Vec<(Uuid, DashboardLink)>> {
    let rows = sqlx::query!(
        r#"SELECT links.location_id, links.id, links.code, isps.name AS isp_name,
                  roles.label AS "role_name?", download_mbps, upload_mbps,
                  monitoring.status AS "status!", monitoring.status_since AS "status_since?",
                  last_replied_at AS "last_replied_at?", own_address AS "own_address?",
                  static_ipv4 AS "static_ipv4?", latest.avg_ms AS "avg_ms?",
                  ((latest.sent - latest.received) * 100.0 / nullif(latest.sent, 0))::real
                      AS loss_percent
           FROM unnest($1::uuid[]) WITH ORDINALITY AS wanted (location_id, place)
           JOIN links ON links.location_id = wanted.location_id
           JOIN link_monitoring AS monitoring ON monitoring.link_id = links.id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN link_checks AS latest ON latest.link_id = links.id
                AND latest.checked_at = last_checked_at AND monitoring.status <> 'unmonitored'
           WHERE links.stage NOT IN ('terminated', 'not_feasible')
           ORDER BY wanted.place, roles.position NULLS LAST, links.code"#,
        location_ids
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            let address = pinged_address(row.own_address.as_deref(), row.static_ipv4.as_deref());
            let link = DashboardLink {
                id: row.id,
                code: row.code,
                isp_name: row.isp_name,
                role_name: row.role_name,
                status: parse_stored(&row.status)?,
                status_since: row.status_since,
                last_replied_at: row.last_replied_at,
                address: address.map(|address| address.to_string()),
                download_mbps: row.download_mbps,
                upload_mbps: row.upload_mbps,
                avg_ms: row.avg_ms,
                loss_percent: row.loss_percent,
            };
            Ok((row.location_id, link))
        })
        .collect()
}

/// Adds up each link of a customer that was checked since a time. Leaves out
/// links that ended and sites that are closed, as [`sites`] does.
pub async fn link_figures(
    conn: &mut PgConnection,
    user_id: Uuid,
    since: DateTime<Utc>,
) -> sqlx::Result<Vec<LinkFigures>> {
    let rows = sqlx::query!(
        r#"SELECT links.id, links.location_id, checks AS "checks!",
                  failed_checks AS "failed_checks!", sent AS "sent!", received AS "received!",
                  latency_sum_ms AS "latency_sum_ms!", min_ms, max_ms,
                  jitter_sum_ms AS "jitter_sum_ms!", jitter_checks AS "jitter_checks!",
                  monitored AS "monitored!", down AS "down!", weak AS "weak!",
                  outages AS "outages!", longest AS "longest!"
           FROM link_figures($2, ARRAY(
                SELECT links.id FROM links
                JOIN locations ON locations.id = links.location_id
                JOIN user_projects ON user_projects.project_id = locations.project_id
                WHERE user_projects.user_id = $1 AND locations.status <> 'closed'
                  AND links.stage NOT IN ('terminated', 'not_feasible'))) AS figures
           JOIN links ON links.id = figures.link_id
           ORDER BY links.code"#,
        user_id,
        since
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| LinkFigures {
            link_id: row.id,
            location_id: row.location_id,
            checks: Tally {
                checks: row.checks,
                failed_checks: row.failed_checks,
                sent: row.sent,
                received: row.received,
                latency_sum_ms: row.latency_sum_ms,
                min_ms: row.min_ms,
                max_ms: row.max_ms,
                jitter_sum_ms: row.jitter_sum_ms,
                jitter_checks: row.jitter_checks,
            },
            times: StatusTimes {
                monitored_seconds: row.monitored,
                down_seconds: row.down,
                weak_seconds: row.weak,
                outages: row.outages,
                longest_outage_seconds: row.longest,
            },
        })
        .collect())
}
