//! The `invoices` table.

use chrono::{DateTime, NaiveDate, Utc};
use domain::{
    invoices::{
        Invoice, InvoiceDetails, InvoiceFilter, InvoiceKind, InvoiceStatus, InvoiceSummary,
        NewInvoice, Numbering, Party,
    },
    shared::PageRequest,
    tax::PlaceOfSupply,
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::{invoice_lines, payments, stored::parse_stored};

/// An `invoices` row with what was paid and taken back.
struct InvoiceRow {
    id: Uuid,
    kind: String,
    number: Option<String>,
    status: String,
    project_id: Uuid,
    project_name: String,
    buyer_name: String,
    issued_on: Option<NaiveDate>,
    due_on: Option<NaiveDate>,
    currency: String,
    net: i64,
    tax: i64,
    paid: i64,
    credited: i64,
    created_at: DateTime<Utc>,
    matches: i64,
}

impl TryFrom<InvoiceRow> for Invoice {
    type Error = sqlx::Error;

    fn try_from(row: InvoiceRow) -> Result<Self, Self::Error> {
        let kind = parse_stored(&row.kind)?;
        let total = row.net + row.tax;
        Ok(Self {
            id: row.id,
            kind,
            number: row.number,
            status: parse_stored(&row.status)?,
            project_id: row.project_id,
            project_name: row.project_name,
            buyer_name: row.buyer_name,
            issued_on: row.issued_on,
            due_on: row.due_on,
            currency: row.currency,
            net: row.net,
            tax: row.tax,
            total,
            paid: row.paid,
            credited: row.credited,
            open: match kind {
                InvoiceKind::Invoice => total - row.paid - row.credited,
                // It lowers what is left to pay on the invoice it corrects.
                InvoiceKind::CreditNote => 0,
            },
            created_at: row.created_at,
        })
    }
}

/// Lists invoices and credit notes, drafts and newest first, and counts how many
/// there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &InvoiceFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Invoice>, i64)> {
    let rows = select(conn, None, filter, page).await?;
    let total = rows.first().map_or(0, |row| row.matches);
    let invoices = rows
        .into_iter()
        .map(Invoice::try_from)
        .collect::<Result<_, _>>()?;
    Ok((invoices, total))
}

/// Loads invoices that match.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &InvoiceFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<InvoiceRow>> {
    sqlx::query_as!(
        InvoiceRow,
        r#"WITH sums AS (
               SELECT invoices.id, invoices.kind, invoices.number, invoices.project_id,
                      projects.name AS project_name, invoices.buyer ->> 'name' AS buyer_name,
                      invoices.issued_on, invoices.due_on, invoices.currency, invoices.net,
                      invoices.tax, invoices.created_at,
                      -- Late or not depends on the day where the seller is.
                      (now() AT TIME ZONE countries.time_zone)::date AS today,
                      (SELECT coalesce(sum(amount + withheld), 0)::bigint FROM payments
                       WHERE invoice_id = invoices.id) AS paid,
                      (SELECT coalesce(sum(credits.net + credits.tax), 0)::bigint
                       FROM invoices AS credits WHERE credits.corrects_id = invoices.id) AS credited
               FROM invoices
               JOIN projects ON projects.id = invoices.project_id
               JOIN sellers ON sellers.id = invoices.seller_id
               JOIN countries ON countries.code = sellers.country_code
               WHERE ($1::uuid IS NULL OR invoices.id = $1)
                 AND ($2::text IS NULL OR strpos(
                      lower(concat_ws(' ', invoices.number, invoices.buyer ->> 'name',
                                      projects.name)), lower($2)) > 0)
                 AND ($3::uuid IS NULL OR invoices.project_id = $3)
                 AND ($4::text IS NULL OR invoices.kind = $4)
                 AND ($5::uuid IS NULL OR (invoices.number IS NOT NULL AND EXISTS (
                      SELECT 1 FROM user_projects
                      WHERE user_id = $5 AND project_id = invoices.project_id)))
           ), known AS (
               SELECT *, CASE
                   WHEN number IS NULL THEN 'draft'
                   WHEN net + tax > 0 AND credited >= net + tax THEN 'credited'
                   WHEN kind = 'credit_note' OR paid + credited >= net + tax THEN 'paid'
                   WHEN due_on < today THEN 'overdue'
                   WHEN paid > 0 THEN 'part_paid'
                   ELSE 'unpaid'
               END AS status
               FROM sums
           )
           SELECT id, kind, number, status AS "status!", project_id, project_name,
                  buyer_name AS "buyer_name!", issued_on, due_on, currency, net, tax,
                  paid AS "paid!", credited AS "credited!", created_at,
                  count(*) OVER () AS "matches!"
           FROM known
           WHERE $6::text IS NULL OR (status = $6 AND (kind = 'invoice' OR $6 = 'draft'))
           ORDER BY issued_on DESC NULLS FIRST, created_at DESC, id
           LIMIT $7 OFFSET $8"#,
        id,
        filter.search,
        filter.project_id,
        filter.kind.map(InvoiceKind::as_str),
        filter.visible_to,
        filter.status.map(InvoiceStatus::as_str),
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await
}

/// Loads an invoice with everything on it, if the given customer login can see
/// it.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
    visible_to: Option<Uuid>,
) -> sqlx::Result<Option<InvoiceDetails>> {
    let filter = InvoiceFilter {
        visible_to,
        ..InvoiceFilter::default()
    };
    let Some(row) = select(&mut *conn, Some(id), &filter, PageRequest::new(None, None))
        .await?
        .pop()
    else {
        return Ok(None);
    };
    let printed = sqlx::query!(
        r#"SELECT billing_profile_id, seller_id, corrects_id, seller AS "seller: Json<Party>",
                  buyer AS "buyer: Json<Party>", place_country, place_region, place_name,
                  is_zero_rated, note
           FROM invoices WHERE id = $1"#,
        id
    )
    .fetch_one(&mut *conn)
    .await?;
    let corrects = match printed.corrects_id {
        Some(original) => summaries(&mut *conn, Some(original), None).await?.pop(),
        None => None,
    };
    Ok(Some(InvoiceDetails {
        invoice: row.try_into()?,
        billing_profile_id: printed.billing_profile_id,
        seller_id: printed.seller_id,
        place: PlaceOfSupply {
            country: printed.place_country,
            region: printed.place_region,
        },
        is_zero_rated: printed.is_zero_rated,
        seller: printed.seller.0,
        buyer: printed.buyer.0,
        place_of_supply: printed.place_name,
        note: printed.note,
        corrects,
        lines: invoice_lines::list(&mut *conn, id).await?,
        payments: payments::list(&mut *conn, id).await?,
        credit_notes: summaries(conn, None, Some(id)).await?,
    }))
}

/// Loads one issued document, or the credit notes for one.
async fn summaries(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    corrects_id: Option<Uuid>,
) -> sqlx::Result<Vec<InvoiceSummary>> {
    sqlx::query_as!(
        InvoiceSummary,
        r#"SELECT id, number AS "number!", issued_on AS "issued_on!", net + tax AS "total!"
           FROM invoices
           WHERE ($1::uuid IS NULL OR id = $1) AND ($2::uuid IS NULL OR corrects_id = $2)
             AND number IS NOT NULL
           ORDER BY issued_on, created_at"#,
        id,
        corrects_id
    )
    .fetch_all(conn)
    .await
}

/// Makes others who invoice the same project wait until this transaction ends.
/// Every change to an invoice takes this lock first, so that two people cannot
/// take back or pay the same amount twice.
pub async fn lock_project(conn: &mut PgConnection, project_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "SELECT pg_advisory_xact_lock(hashtextextended('invoices:' || $1::text, 0))",
        project_id.to_string()
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}

/// Stores an invoice or credit note with its lines.
pub async fn insert(conn: &mut PgConnection, id: Uuid, invoice: &NewInvoice) -> sqlx::Result<()> {
    let numbering = invoice.numbering.as_ref();
    sqlx::query!(
        "INSERT INTO invoices
             (id, kind, corrects_id, project_id, billing_profile_id, seller_id, number, issued_on,
              due_on, currency, seller, buyer, place_country, place_region, place_name,
              is_zero_rated, note, net, tax)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18,
                 $19)",
        id,
        invoice.kind.as_str(),
        invoice.corrects_id,
        invoice.project_id,
        invoice.billing_profile_id,
        invoice.seller_id,
        numbering.map(|numbering| &numbering.number),
        numbering.map(|numbering| numbering.issued_on),
        numbering.and_then(|numbering| numbering.due_on),
        invoice.currency,
        Json(&invoice.seller) as _,
        Json(&invoice.buyer) as _,
        invoice.place.country,
        invoice.place.region,
        invoice.place_name,
        invoice.is_zero_rated,
        invoice.note,
        invoice.net(),
        invoice.tax()
    )
    .execute(&mut *conn)
    .await?;
    for (position, line) in (1..).zip(&invoice.lines) {
        invoice_lines::insert(&mut *conn, id, position, line).await?;
    }
    Ok(())
}

/// Turns a draft into an invoice. Adds up its taxes again, so store those first.
pub async fn issue(
    conn: &mut PgConnection,
    id: Uuid,
    numbering: &Numbering,
    (seller, buyer): (&Party, &Party),
    note: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE invoices
         SET number = $2, issued_on = $3, due_on = $4, seller = $5, buyer = $6, note = $7,
             tax = (SELECT coalesce(sum(amount), 0) FROM invoice_line_taxes
                    JOIN invoice_lines ON invoice_lines.id = invoice_line_taxes.line_id
                    WHERE invoice_lines.invoice_id = $1)
         WHERE id = $1 AND number IS NULL",
        id,
        numbering.number,
        numbering.issued_on,
        numbering.due_on,
        Json(seller) as _,
        Json(buyer) as _,
        note
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Throws a draft away. An issued invoice stays.
pub async fn delete_draft(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM invoices WHERE id = $1 AND number IS NULL", id)
        .execute(conn)
        .await?;
    Ok(())
}
