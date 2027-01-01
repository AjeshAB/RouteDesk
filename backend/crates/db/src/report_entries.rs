//! Income and costs for reports, from the tables of invoices, ISP payments and
//! expenses.

use domain::reports::{ReportEntry, ReportFilter};
use sqlx::PgConnection;

use crate::stored::parse_stored;

/// Loads the entries that match, newest first, but no more than `limit`. What ISPs
/// still have to be paid is not stored anywhere, so the caller adds it.
///
/// An invoice counts as paid on the day on which the last of it arrived, and its
/// credit notes with it.
pub async fn list(
    conn: &mut PgConnection,
    filter: &ReportFilter,
    limit: i64,
) -> sqlx::Result<Vec<ReportEntry>> {
    let rows = sqlx::query!(
        r#"WITH originals AS (
               -- Every invoice with the day on which nothing was left to pay.
               SELECT invoices.id,
                      CASE WHEN invoices.net + invoices.tax <= paid.amount + credited.amount
                           THEN coalesce(paid.last_day, credited.last_day, invoices.issued_on)
                      END AS paid_on
               FROM invoices
               CROSS JOIN LATERAL (
                   SELECT coalesce(sum(amount + withheld), 0) AS amount, max(paid_on) AS last_day
                   FROM payments WHERE invoice_id = invoices.id) AS paid
               CROSS JOIN LATERAL (
                   SELECT coalesce(sum(net + tax), 0) AS amount, max(issued_on) AS last_day
                   FROM invoices AS credits WHERE credits.corrects_id = invoices.id) AS credited
               WHERE invoices.kind = 'invoice' AND invoices.number IS NOT NULL
           ), entries AS (
               SELECT invoices.kind, invoices.id AS record_id, invoices.number,
                      invoice_lines.description, invoices.project_id,
                      coalesce(invoice_lines.charge_id, corrected.charge_id) AS charge_id,
                      NULL::uuid AS location_id, NULL::uuid AS isp_id,
                      coalesce(invoices.due_on, invoices.issued_on) AS due_on, originals.paid_on,
                      invoices.currency,
                      CASE invoices.kind WHEN 'invoice' THEN 1 ELSE -1 END
                          * invoice_lines.net AS net,
                      CASE invoices.kind WHEN 'invoice' THEN 1 ELSE -1 END
                          * (SELECT coalesce(sum(amount), 0)::bigint FROM invoice_line_taxes
                             WHERE line_id = invoice_lines.id) AS tax
               FROM invoice_lines
               JOIN invoices ON invoices.id = invoice_lines.invoice_id
               JOIN originals ON originals.id = coalesce(invoices.corrects_id, invoices.id)
               LEFT JOIN invoice_lines AS corrected ON corrected.id = invoice_lines.corrects_id
               WHERE invoices.number IS NOT NULL
               UNION ALL
               SELECT 'isp_payment', isp_payments.id, isp_payments.bill_number, NULL, NULL,
                      lines.charge_id, NULL, isp_payments.isp_id, lines.due_on,
                      isp_payments.paid_on, isp_payments.currency, lines.net, lines.tax
               FROM isp_payment_lines AS lines
               JOIN isp_payments ON isp_payments.id = lines.payment_id
               WHERE isp_payments.status = 'paid'
               UNION ALL
               -- A refund has the same share of tax as what was paid.
               SELECT 'isp_refund', isp_payments.id, isp_payments.bill_number, NULL, NULL,
                      lines.charge_id, NULL, isp_payments.isp_id, isp_refunds.settled_on,
                      isp_refunds.settled_on, isp_payments.currency, -share.net,
                      share.net - isp_refunds.amount
               FROM isp_refunds
               JOIN isp_payment_lines AS lines ON lines.id = isp_refunds.line_id
               JOIN isp_payments ON isp_payments.id = lines.payment_id
               CROSS JOIN LATERAL (
                   SELECT round(isp_refunds.amount::numeric * lines.net
                                / nullif(lines.net + lines.tax, 0))::bigint AS net) AS share
               WHERE isp_refunds.status = 'received' AND isp_payments.status = 'paid'
               UNION ALL
               SELECT expenses.kind || '_expense', expenses.id, expenses.reference,
                      concat_ws(': ', types.label, expenses.description), NULL, NULL,
                      expenses.location_id, NULL, expenses.spent_on, expenses.spent_on,
                      expenses.currency, expenses.amount, 0
               FROM expenses JOIN list_options AS types ON types.id = expenses.type_id
           ), known AS (
               SELECT entries.kind, entries.record_id, entries.number,
                      coalesce(entries.description, charges.description, types.label)
                          AS description,
                      projects.id AS project_id, projects.name AS project_name,
                      locations.id AS location_id, locations.name AS location_name,
                      links.code AS link_code, isps.id AS isp_id, isps.name AS isp_name,
                      entries.due_on, entries.paid_on, links.live_on AS activated_on,
                      charges.starts_on AS commenced_on, entries.currency, entries.net,
                      entries.tax,
                      CASE $1::text WHEN 'due' THEN entries.due_on
                                    WHEN 'paid' THEN entries.paid_on
                                    WHEN 'activation' THEN links.live_on
                                    ELSE charges.starts_on END AS day
               FROM entries
               LEFT JOIN charges ON charges.id = entries.charge_id
               LEFT JOIN list_options AS types ON types.id = charges.type_id
               LEFT JOIN links ON links.id = charges.link_id
               LEFT JOIN locations ON locations.id
                   = coalesce(entries.location_id, charges.location_id, links.location_id)
               LEFT JOIN projects ON projects.id
                   = coalesce(entries.project_id, charges.project_id, locations.project_id)
               LEFT JOIN isps ON isps.id = coalesce(entries.isp_id, links.isp_id)
           )
           SELECT kind AS "kind!", record_id, number, description AS "description!",
                  project_id AS "project_id?", project_name AS "project_name?",
                  location_id AS "location_id?", location_name AS "location_name?",
                  link_code AS "link_code?", isp_id AS "isp_id?", isp_name AS "isp_name?",
                  due_on AS "due_on!", paid_on, activated_on, commenced_on AS "commenced_on?",
                  currency AS "currency!", net AS "net!", tax AS "tax!"
           FROM known
           WHERE day IS NOT NULL
             AND ($2::date IS NULL OR day >= $2) AND ($3::date IS NULL OR day <= $3)
             AND ($4::uuid IS NULL OR project_id = $4)
             AND ($5::uuid IS NULL OR isp_id = $5)
           ORDER BY day DESC, kind, number, record_id
           LIMIT $6"#,
        filter.basis.as_str(),
        filter.from,
        filter.to,
        filter.project_id,
        filter.isp_id,
        limit
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ReportEntry {
                kind: parse_stored(&row.kind)?,
                record_id: row.record_id,
                number: row.number,
                description: row.description,
                project_id: row.project_id,
                project_name: row.project_name,
                location_id: row.location_id,
                location_name: row.location_name,
                link_code: row.link_code,
                isp_id: row.isp_id,
                isp_name: row.isp_name,
                due_on: row.due_on,
                paid_on: row.paid_on,
                activated_on: row.activated_on,
                commenced_on: row.commenced_on,
                currency: row.currency,
                net: row.net,
                tax: row.tax,
            })
        })
        .collect()
}
