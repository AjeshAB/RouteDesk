//! What monitored links can be filtered by.

use domain::monitoring::{FilterChoice, LocationChoice, MonitorFilterChoices};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Value and label of an entry.
type Pairs = Json<Vec<(String, String)>>;

/// Lists every project, location, state, provider, role and connection type that
/// a link has. Customers only get those of links in their own projects.
pub async fn choices(
    conn: &mut PgConnection,
    visible_to: Option<Uuid>,
) -> sqlx::Result<MonitorFilterChoices> {
    let row = sqlx::query!(
        r#"SELECT jsonb_agg(DISTINCT jsonb_build_array(projects.id, projects.name))
                      AS "projects: Pairs",
                  jsonb_agg(DISTINCT jsonb_build_array(locations.id, locations.name, projects.id))
                      AS "locations: Json<Vec<(Uuid, String, Uuid)>>",
                  jsonb_agg(DISTINCT jsonb_build_array(
                      regions.country_code || '-' || regions.code, regions.name))
                      FILTER (WHERE regions.code IS NOT NULL) AS "regions: Pairs",
                  jsonb_agg(DISTINCT jsonb_build_array(isps.id, isps.name)) AS "isps: Pairs",
                  jsonb_agg(DISTINCT jsonb_build_array(roles.id, roles.label))
                      FILTER (WHERE roles.id IS NOT NULL) AS "roles: Pairs",
                  jsonb_agg(DISTINCT jsonb_build_array(types.id, types.label))
                      FILTER (WHERE types.id IS NOT NULL) AS "types: Pairs"
           FROM links
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN regions ON regions.country_code = locations.country_code
                AND regions.code = locations.region_code
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN list_options AS types ON types.id = links.connection_type_id
           WHERE links.stage NOT IN ('terminated', 'not_feasible')
             AND ($1::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_projects
                  WHERE user_id = $1 AND project_id = projects.id))"#,
        visible_to
    )
    .fetch_one(conn)
    .await?;
    let mut locations: Vec<_> = row
        .locations
        .map(|Json(list)| list)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name, project_id)| LocationChoice {
            id,
            name,
            project_id,
        })
        .collect();
    locations.sort_by_key(|location| location.name.to_lowercase());
    Ok(MonitorFilterChoices {
        projects: sorted(row.projects),
        locations,
        regions: sorted(row.regions),
        isps: sorted(row.isps),
        roles: sorted(row.roles),
        connection_types: sorted(row.types),
    })
}

/// Puts entries in the order of their labels.
fn sorted(pairs: Option<Pairs>) -> Vec<FilterChoice> {
    let mut choices: Vec<_> = pairs
        .map(|Json(list)| list)
        .unwrap_or_default()
        .into_iter()
        .map(|(value, label)| FilterChoice { value, label })
        .collect();
    choices.sort_by_key(|choice| choice.label.to_lowercase());
    choices
}
