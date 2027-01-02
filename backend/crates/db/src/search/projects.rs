//! Searching projects.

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
        "SELECT id, 'project' AS page, id AS page_id, id AS project_id, name AS title, code,
                NULL AS context, status, NULL::text[] AS fact_keys, NULL::text[] AS fact_values, details, created_at
         FROM projects
         WHERE $8::text IS NULL OR status = $8",
        scope.state
    )
}
