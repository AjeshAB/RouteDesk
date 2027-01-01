//! Monitored links with what alerts have to know about them.

use chrono::{DateTime, Utc};
use domain::alerts::{AlertTarget, AlertWords, LiveLink};
use sqlx::{PgConnection, types::Json};

use crate::stored::parse_stored;

/// Lists every link that is monitored and has a status.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<LiveLink>> {
    let rows = sqlx::query!(
        r#"SELECT links.id, links.code, links.location_id, locations.project_id,
                  locations.name AS location, projects.name AS project, isps.name AS isp,
                  countries.time_zone,
                  (extract(epoch FROM (now() AT TIME ZONE countries.time_zone)
                      - (now() AT TIME ZONE 'UTC')) / 60)::integer AS "utc_offset_minutes!",
                  -- Roles are an editable list. Its first one is the primary role.
                  coalesce(roles.position = (SELECT min(position) FROM list_options
                                             WHERE list = 'link_role'), FALSE) AS "is_primary!",
                  monitoring.status AS "status!", monitoring.status_since AS "status_since!",
                  latest.avg_ms AS "avg_ms?",
                  ((latest.sent - latest.received) * 100.0 / latest.sent)::real AS loss_percent,
                  (SELECT coalesce(jsonb_agg(jsonb_build_array(started_at, ended_at)
                              ORDER BY started_at), '[]')
                   FROM link_status_periods AS period
                   WHERE period.link_id = links.id AND period.status = 'down'
                     AND (started_at > now() - interval '7 days' OR ended_at IS NULL
                          OR ended_at > now() - interval '1 day'))
                      AS "outages!: Json<Vec<(DateTime<Utc>, Option<DateTime<Utc>>)>>"
           FROM link_monitoring AS monitoring
           JOIN links ON links.id = monitoring.link_id
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN countries ON countries.code = locations.country_code
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN link_checks AS latest ON latest.link_id = links.id
                AND latest.checked_at = monitoring.last_checked_at
           WHERE monitoring.status IN ('up', 'weak', 'down')
           ORDER BY links.code"#
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(LiveLink {
                target: AlertTarget {
                    project_id: Some(row.project_id),
                    location_id: Some(row.location_id),
                    link_id: Some(row.id),
                },
                words: AlertWords {
                    project: row.project,
                    location: row.location,
                    link: row.code,
                    isp: row.isp,
                    ..AlertWords::default()
                },
                time_zone: row.time_zone,
                utc_offset_minutes: row.utc_offset_minutes,
                is_primary: row.is_primary,
                status: parse_stored(&row.status)?,
                status_since: row.status_since,
                latest: row.loss_percent.map(|loss| (row.avg_ms, loss)),
                outages: row.outages.0,
            })
        })
        .collect()
}
