//! Searching ISPs.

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
        "SELECT id, 'isp' AS page, id AS page_id, NULL::uuid AS project_id, name AS title,
                NULL AS code, NULL AS context,
                CASE WHEN NOT is_active THEN 'inactive' END AS status,
                NULL::text[] AS fact_keys, NULL::text[] AS fact_values, details, created_at
         FROM isps"
    )
}
