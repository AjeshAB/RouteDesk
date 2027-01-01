//! Searching roles.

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
        "SELECT id, 'role' AS page, id AS page_id, NULL::uuid AS project_id, name AS title,
                NULL AS code, nullif(description, '') AS context, NULL AS status,
                NULL::text[] AS fact_keys, NULL::text[] AS fact_values, NULL::jsonb AS details, created_at
         FROM roles"
    )
}
