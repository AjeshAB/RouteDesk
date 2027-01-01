//! ISP charges with all that decides when they have to be paid.

use std::collections::HashMap;

use chrono::NaiveDate;
use domain::{
    charges::Charge,
    isp_payments::{CostIsp, CostLink, CostLocation, IspCost},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::charges;

/// Loads what ISPs cost, sorted by project, location and link. Without `ids`, costs
/// of links that turned out to be impossible are left out: nobody pays for them.
pub async fn list(conn: &mut PgConnection, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<IspCost>> {
    let costs = charges::list_costs(&mut *conn, ids).await?;
    let places = sqlx::query!(
        r#"WITH places AS (
               SELECT charges.id, projects.id AS project_id, projects.name AS project_name,
                      -- A project has no place of its own, so that of a site has to do.
                      coalesce(countries.time_zone,
                               (SELECT countries.time_zone FROM locations AS sites
                                JOIN countries ON countries.code = sites.country_code
                                WHERE sites.project_id = projects.id
                                ORDER BY sites.created_at LIMIT 1), 'UTC') AS time_zone,
                      locations.id AS location_id, locations.name AS location_name,
                      links.id AS link_id, links.code AS link_code, links.live_on,
                      links.terminated_on, isps.id AS isp_id, isps.name AS isp_name,
                      charges.created_at
               FROM charges
               LEFT JOIN links ON links.id = charges.link_id
               LEFT JOIN isps ON isps.id = links.isp_id
               LEFT JOIN locations
                   ON locations.id = coalesce(charges.location_id, links.location_id)
               LEFT JOIN countries ON countries.code = locations.country_code
               JOIN projects ON projects.id = coalesce(charges.project_id, locations.project_id)
               WHERE charges.side = 'isp'
                 AND CASE WHEN $1::uuid[] IS NULL
                          THEN links.stage IS DISTINCT FROM 'not_feasible'
                          ELSE charges.id = ANY ($1) END
           )
           SELECT id, project_id, project_name, time_zone AS "time_zone!",
                  (now() AT TIME ZONE time_zone)::date AS "today!",
                  location_id AS "location_id?", location_name AS "location_name?",
                  link_id AS "link_id?", link_code AS "link_code?", live_on AS "live_on?",
                  terminated_on AS "terminated_on?", isp_id AS "isp_id?", isp_name AS "isp_name?"
           FROM places
           ORDER BY lower(project_name), project_id, lower(location_name) NULLS FIRST,
                    location_id, link_code NULLS FIRST, created_at, id"#,
        ids
    )
    .fetch_all(&mut *conn)
    .await?;
    let held = sqlx::query!(
        "SELECT charge_id, period_start, period_end
         FROM isp_payment_lines
         WHERE holds_period AND ($1::uuid[] IS NULL OR charge_id = ANY ($1))
         ORDER BY period_start",
        ids
    )
    .fetch_all(conn)
    .await?;

    let mut costs: HashMap<Uuid, Charge> = costs.into_iter().map(|cost| (cost.id, cost)).collect();
    let mut taken: HashMap<Uuid, Vec<(NaiveDate, NaiveDate)>> = HashMap::new();
    for row in held {
        let days = (row.period_start, row.period_end);
        taken.entry(row.charge_id).or_default().push(days);
    }
    Ok(places
        .into_iter()
        .filter_map(|row| {
            Some(IspCost {
                charge: costs.remove(&row.id)?,
                project_id: row.project_id,
                project_name: row.project_name,
                time_zone: row.time_zone,
                today: row.today,
                location: row
                    .location_id
                    .zip(row.location_name)
                    .map(|(id, name)| CostLocation { id, name }),
                link: row.link_id.zip(row.link_code).map(|(id, code)| CostLink {
                    id,
                    code,
                    live_on: row.live_on,
                    terminated_on: row.terminated_on,
                }),
                isp: row
                    .isp_id
                    .zip(row.isp_name)
                    .map(|(id, name)| CostIsp { id, name }),
                taken: taken.remove(&row.id).unwrap_or_default(),
            })
        })
        .collect())
}
