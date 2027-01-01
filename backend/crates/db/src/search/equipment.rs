//! Searching the devices of links.

use sqlx::PgConnection;

use super::{
    SearchScope,
    found_query::{FoundRow, find_records},
};

pub(super) async fn find(
    conn: &mut PgConnection,
    scope: &SearchScope,
) -> sqlx::Result<Vec<FoundRow>> {
    find_records!(
        conn,
        scope,
        "SELECT equipment.id, 'link' AS page, links.id AS page_id, locations.project_id,
                types.label AS title, NULL AS code,
                concat_ws(', ', projects.name, locations.name, isps.name) AS context,
                NULL AS status, NULL::text[] AS fact_keys, NULL::text[] AS fact_values, equipment.details, equipment.created_at
         FROM link_equipment AS equipment
         JOIN links ON links.id = equipment.link_id
         JOIN locations ON locations.id = links.location_id
         JOIN projects ON projects.id = locations.project_id
         JOIN isps ON isps.id = links.isp_id
         JOIN list_options AS types ON types.id = equipment.type_id"
    )
}
