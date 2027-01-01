//! Searching payments to ISPs by what is on the bill and what they were for.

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
        "SELECT isp_payments.id, 'isp_payment' AS page, isp_payments.id AS page_id,
                NULL::uuid AS project_id,
                concat_ws(' ', coalesce(isps.name, 'No ISP'),
                          to_char(isp_payments.paid_on, 'FMDD Mon YYYY')) AS title,
                NULL AS code, sums.places AS context,
                nullif(isp_payments.status, 'paid') AS status,
                ARRAY['bill_number', 'reference', 'amount', 'note', 'reason'] AS fact_keys,
                ARRAY[isp_payments.bill_number, isp_payments.reference,
                      (sums.total / 100.0)::numeric(20, 2)::text,
                      isp_payments.note, isp_payments.reason] AS fact_values,
                NULL::jsonb AS details, isp_payments.created_at
         FROM isp_payments
         LEFT JOIN isps ON isps.id = isp_payments.isp_id
         CROSS JOIN LATERAL (
             SELECT sum(lines.net + lines.tax) AS total,
                    string_agg(DISTINCT concat_ws(', ', projects.name, locations.name, links.code),
                               '; ') AS places
             FROM isp_payment_lines AS lines
             JOIN charges ON charges.id = lines.charge_id
             LEFT JOIN links ON links.id = charges.link_id
             LEFT JOIN locations
                 ON locations.id = coalesce(charges.location_id, links.location_id)
             LEFT JOIN projects
                 ON projects.id = coalesce(charges.project_id, locations.project_id)
             WHERE lines.payment_id = isp_payments.id
         ) AS sums"
    )
}
