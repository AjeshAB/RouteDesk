//! Searching billing profiles.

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
        "SELECT profiles.id, 'project' AS page, projects.id AS page_id, profiles.project_id,
                profiles.legal_name AS title, NULL AS code, projects.name AS context,
                NULL AS status,
                ARRAY['tax_number', 'address', 'invoice_emails'] AS fact_keys,
                ARRAY[
                    profiles.tax_number,
                    concat_ws(', ', profiles.address, profiles.city,
                              profiles.postal_code),
                    array_to_string(profiles.invoice_emails, ', ')
                ] AS fact_values,
                profiles.details, profiles.created_at
         FROM billing_profiles AS profiles
         JOIN projects ON projects.id = profiles.project_id"
    )
}
