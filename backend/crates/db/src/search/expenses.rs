//! Searching expenses. Who sees only one kind finds only that.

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
        "SELECT expenses.id, 'expense' AS page, expenses.id AS page_id, projects.id AS project_id,
                expenses.description AS title, NULL AS code,
                coalesce(nullif(concat_ws(', ', projects.name, locations.name), ''), 'Office')
                    AS context,
                NULL AS status,
                ARRAY['type', 'paid_to', 'reference', 'amount'] AS fact_keys,
                ARRAY[types.label, expenses.paid_to, expenses.reference,
                      (expenses.amount / 100.0)::numeric(20, 2)::text] AS fact_values,
                NULL::jsonb AS details, expenses.created_at
         FROM expenses
         JOIN list_options AS types ON types.id = expenses.type_id
         LEFT JOIN locations ON locations.id = expenses.location_id
         LEFT JOIN projects ON projects.id = locations.project_id
         WHERE expenses.kind = ANY ($8::text[])",
        &scope.expense_kinds
    )
}
