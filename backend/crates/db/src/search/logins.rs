//! Searching the logins of links. Passwords are never searched.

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
        "SELECT logins.id, 'link' AS page, links.id AS page_id, locations.project_id,
                logins.name AS title, NULL AS code,
                concat_ws(', ', projects.name, locations.name, isps.name) AS context,
                NULL AS status,
                ARRAY['address', 'username', 'note'] AS fact_keys,
                ARRAY[logins.address, logins.username, logins.notes] AS fact_values,
                NULL::jsonb AS details, logins.created_at
         FROM link_credentials AS logins
         JOIN links ON links.id = logins.link_id
         JOIN locations ON locations.id = links.location_id
         JOIN projects ON projects.id = locations.project_id
         JOIN isps ON isps.id = links.isp_id"
    )
}
