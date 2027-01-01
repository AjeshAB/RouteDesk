//! What an import is compared with. It reads `locations` and `links` in one go
//! instead of page by page.

use domain::{links::Stage, site_imports::ExistingSite};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists every location of a project with the roles and circuit IDs of its
/// links. Links that are over do not count.
pub async fn list_sites(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> sqlx::Result<Vec<ExistingSite>> {
    let ends = Stage::end_keys();
    sqlx::query_as!(
        ExistingSite,
        r#"SELECT locations.id, locations.name,
                  array_remove(array_agg(links.role_id), NULL) AS "role_ids!",
                  array_remove(array_agg(links.circuit_id), NULL) AS "circuit_ids!"
           FROM locations
           LEFT JOIN links ON links.location_id = locations.id AND links.stage <> ALL($2)
           WHERE locations.project_id = $1
           GROUP BY locations.id"#,
        project_id,
        &ends
    )
    .fetch_all(conn)
    .await
}
