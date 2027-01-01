//! Searching contacts. Customers do not find them by their notes.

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
        "SELECT contacts.id,
                CASE WHEN contacts.link_id IS NOT NULL THEN 'link'
                     WHEN contacts.location_id IS NOT NULL THEN 'location'
                     WHEN contacts.project_id IS NOT NULL THEN 'project'
                     ELSE 'isp' END AS page,
                coalesce(contacts.link_id, contacts.location_id, contacts.project_id,
                         contacts.isp_id) AS page_id,
                projects.id AS project_id, contacts.name AS title, NULL AS code,
                concat_ws(', ', projects.name, locations.name, isps.name) AS context,
                NULL AS status,
                ARRAY[
                    'phone', 'whatsapp', 'email', 'purpose', 'job_title', 'available', 'note'
                ] AS fact_keys,
                ARRAY[
                    contacts.phone, contacts.whatsapp, contacts.email, contacts.purpose,
                    contacts.job_title, contacts.available,
                    CASE WHEN $4::uuid IS NULL THEN contacts.notes END
                ] AS fact_values,
                NULL::jsonb AS details, contacts.created_at
         FROM contacts
         LEFT JOIN links ON links.id = contacts.link_id
         LEFT JOIN locations ON locations.id = coalesce(contacts.location_id, links.location_id)
         LEFT JOIN projects ON projects.id = coalesce(contacts.project_id, locations.project_id)
         LEFT JOIN isps ON isps.id = coalesce(contacts.isp_id, links.isp_id)"
    )
}
