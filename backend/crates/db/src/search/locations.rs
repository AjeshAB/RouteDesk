//! Searching locations.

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
        "SELECT locations.id, 'location' AS page, locations.id AS page_id, locations.project_id,
                locations.name AS title, locations.code,
                concat_ws(', ', projects.name, locations.city) AS context, locations.status,
                ARRAY['address', 'postal_code', 'state', 'type', 'product'] AS fact_keys,
                ARRAY[
                    locations.address, locations.postal_code, regions.name, types.label,
                    products.label
                ] AS fact_values,
                locations.details, locations.created_at
         FROM locations
         JOIN projects ON projects.id = locations.project_id
         LEFT JOIN list_options AS types ON types.id = locations.type_id
         LEFT JOIN list_options AS products ON products.id = locations.product_id
         LEFT JOIN regions ON regions.country_code = locations.country_code
                          AND regions.code = locations.region_code
         WHERE $8::text IS NULL OR locations.status = $8",
        scope.state
    )
}
