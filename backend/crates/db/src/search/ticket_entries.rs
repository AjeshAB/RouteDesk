//! Searching what people wrote on tickets. Customers find the replies on tickets
//! that are marked for them, and never notes.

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
        "SELECT entries.id, 'ticket' AS page, tickets.id AS page_id, tickets.project_id,
                tickets.subject AS title, tickets.code, projects.name AS context,
                NULL AS status, ARRAY['message'] AS fact_keys,
                ARRAY[entries.body] AS fact_values,
                NULL::jsonb AS details, entries.created_at
         FROM ticket_entries AS entries
         JOIN tickets ON tickets.id = entries.ticket_id
         LEFT JOIN projects ON projects.id = tickets.project_id
         WHERE $4::uuid IS NULL OR (tickets.is_for_customer AND entries.is_public)"
    )
}
