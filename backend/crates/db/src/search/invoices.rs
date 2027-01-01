//! Searching invoices and credit notes, also by the references of their payments.
//! Customers do not find drafts.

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
        "SELECT invoices.id, 'invoice' AS page, invoices.id AS page_id, invoices.project_id,
                coalesce(invoices.number, 'Draft') AS title, NULL AS code,
                projects.name AS context,
                CASE WHEN invoices.number IS NULL THEN 'draft'
                     WHEN invoices.kind = 'credit_note' THEN 'credit_note' END AS status,
                ARRAY['billed_to', 'note', 'amount', 'payment_references'] AS fact_keys,
                ARRAY[
                    invoices.buyer ->> 'name', invoices.note,
                    ((invoices.net + invoices.tax) / 100.0)::numeric(20, 2)::text,
                    (SELECT string_agg(reference, ', ') FROM payments
                     WHERE invoice_id = invoices.id)
                ] AS fact_values,
                NULL::jsonb AS details, invoices.created_at
         FROM invoices
         JOIN projects ON projects.id = invoices.project_id
         WHERE $4::uuid IS NULL OR invoices.number IS NOT NULL"
    )
}
