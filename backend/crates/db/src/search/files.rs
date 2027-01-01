//! Searching files by their names and notes. Their content is not searched.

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
        "SELECT files.id,
                CASE WHEN files.ticket_id IS NOT NULL THEN 'ticket'
                     WHEN files.link_id IS NOT NULL THEN 'link'
                     WHEN files.location_id IS NOT NULL THEN 'location'
                     WHEN files.project_id IS NOT NULL THEN 'project'
                     ELSE 'isp' END AS page,
                coalesce(files.ticket_id, files.link_id, files.location_id, files.project_id,
                         files.isp_id) AS page_id,
                projects.id AS project_id, files.name AS title, tickets.code,
                nullif(concat_ws(', ', projects.name, locations.name, isps.name), '') AS context,
                NULL AS status,
                ARRAY['type', 'note'] AS fact_keys,
                ARRAY[types.label, files.note] AS fact_values,
                NULL::jsonb AS details, files.created_at
         FROM files
         LEFT JOIN tickets ON tickets.id = files.ticket_id
         LEFT JOIN links ON links.id = coalesce(files.link_id, tickets.link_id)
         LEFT JOIN locations
             ON locations.id = coalesce(files.location_id, links.location_id, tickets.location_id)
         LEFT JOIN projects
             ON projects.id = coalesce(files.project_id, locations.project_id, tickets.project_id)
         LEFT JOIN isps ON isps.id = coalesce(files.isp_id, links.isp_id)
         LEFT JOIN list_options AS types ON types.id = files.type_id
         WHERE files.audience = ANY ($8::text[])
           AND ($4::uuid IS NULL OR files.ticket_id IS NULL OR tickets.is_for_customer)",
        &scope.audiences
    )
}
