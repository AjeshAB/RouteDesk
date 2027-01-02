//! Searching tickets. Customers find those that are marked for them, under the
//! names that they see, and not by their tags
//! or addresses.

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
        "SELECT tickets.id, 'ticket' AS page, tickets.id AS page_id, tickets.project_id,
                tickets.subject AS title, tickets.code,
                nullif(concat_ws(', ', projects.name, locations.name, isps.name), '') AS context,
                CASE WHEN $4::uuid IS NULL THEN statuses.name
                     ELSE coalesce(statuses.customer_name, statuses.name) END AS status,
                ARRAY['description', 'type', 'tags', 'emails'] AS fact_keys,
                ARRAY[
                    tickets.description, types.name,
                    CASE WHEN $4::uuid IS NULL
                         THEN nullif(array_to_string(tickets.tags, ', '), '') END,
                    CASE WHEN $4::uuid IS NULL
                         THEN nullif(concat_ws(', ', tickets.sender,
                                               array_to_string(tickets.email_addresses, ', ')), '')
                    END
                ] AS fact_values,
                tickets.details, tickets.created_at
         FROM tickets
         JOIN ticket_statuses AS statuses ON statuses.id = tickets.status_id
         JOIN ticket_types AS types ON types.id = tickets.type_id
         LEFT JOIN projects ON projects.id = tickets.project_id
         LEFT JOIN locations ON locations.id = tickets.location_id
         LEFT JOIN links ON links.id = tickets.link_id
         LEFT JOIN isps ON isps.id = links.isp_id
         WHERE ($4::uuid IS NULL OR tickets.is_for_customer)
           AND ($8::text IS NULL OR statuses.status_group = $8)",
        scope.state
    )
}
