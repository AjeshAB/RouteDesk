//! Searching people who can log in.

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
        "SELECT id, 'user' AS page, id AS page_id, NULL::uuid AS project_id, full_name AS title,
                NULL AS code, email AS context,
                CASE WHEN NOT is_active THEN 'inactive' END AS status,
                ARRAY['roles'] AS fact_keys,
                ARRAY[(
                    SELECT string_agg(DISTINCT roles.name, ', ') FROM user_access_roles AS held
                    JOIN roles ON roles.id = held.role_id WHERE held.user_id = users.id
                )] AS fact_values,
                NULL::jsonb AS details, created_at
         FROM users"
    )
}
