//! Searching links.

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
        "SELECT links.id, 'link' AS page, links.id AS page_id, locations.project_id,
                concat_ws(', ', isps.name, roles.label) AS title, links.code,
                concat_ws(', ', projects.name, locations.name, locations.city) AS context,
                links.stage AS status,
                ARRAY['circuit_id', 'connection_type'] AS fact_keys,
                ARRAY[links.circuit_id, types.label] AS fact_values,
                links.details, links.created_at
         FROM links
         JOIN locations ON locations.id = links.location_id
         JOIN projects ON projects.id = locations.project_id
         JOIN isps ON isps.id = links.isp_id
         LEFT JOIN list_options AS roles ON roles.id = links.role_id
         LEFT JOIN list_options AS types ON types.id = links.connection_type_id
         WHERE $8::text IS NULL OR links.stage = $8",
        scope.state
    )
}
