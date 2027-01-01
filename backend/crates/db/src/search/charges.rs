//! Searching prices and ISP costs.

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
        "SELECT charges.id,
                CASE WHEN charges.link_id IS NOT NULL THEN 'link'
                     WHEN charges.location_id IS NOT NULL THEN 'location'
                     ELSE 'project' END AS page,
                coalesce(charges.link_id, charges.location_id, charges.project_id) AS page_id,
                projects.id AS project_id, types.label AS title, NULL AS code,
                concat_ws(', ', projects.name, locations.name, isps.name) AS context,
                CASE charges.side WHEN 'isp' THEN 'cost' ELSE 'price' END AS status,
                ARRAY['description', 'amount'] AS fact_keys,
                ARRAY[
                    charges.description, (charges.amount / 100.0)::numeric(20, 2)::text
                ] AS fact_values,
                NULL::jsonb AS details, charges.created_at
         FROM charges
         JOIN list_options AS types ON types.id = charges.type_id
         LEFT JOIN links ON links.id = charges.link_id
         LEFT JOIN locations ON locations.id = coalesce(charges.location_id, links.location_id)
         LEFT JOIN projects ON projects.id = coalesce(charges.project_id, locations.project_id)
         LEFT JOIN isps ON isps.id = links.isp_id
         WHERE charges.side = ANY ($8::text[])",
        &scope.charge_sides
    )
}
