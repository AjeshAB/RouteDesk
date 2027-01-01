//! Searching teams, also by the people in them.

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
        "SELECT id, 'team' AS page, id AS page_id, NULL::uuid AS project_id, name AS title,
                NULL AS code, nullif(description, '') AS context,
                CASE WHEN NOT is_active THEN 'inactive' END AS status,
                ARRAY['people'] AS fact_keys,
                ARRAY[(
                    SELECT string_agg(users.full_name, ', ') FROM team_members AS members
                    JOIN users ON users.id = members.user_id WHERE members.team_id = teams.id
                )] AS fact_values,
                NULL::jsonb AS details, created_at
         FROM teams"
    )
}
