//! The `isp_payments` table.

use chrono::{DateTime, NaiveDate, Utc};
use domain::{
    isp_payments::{
        IspPayment, IspPaymentDetails, IspPaymentFilter, IspPaymentInput, IspPaymentStatus,
        IspRefundFilter,
    },
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{isp_payment_lines, isp_refunds, stored::parse_stored};

/// An `isp_payments` row with what its lines come to.
struct PaymentRow {
    id: Uuid,
    status: String,
    isp_id: Option<Uuid>,
    isp_name: Option<String>,
    summary: String,
    places: String,
    line_count: i64,
    paid_on: NaiveDate,
    method: Option<String>,
    reference: Option<String>,
    bill_number: Option<String>,
    billed_on: Option<NaiveDate>,
    currency: String,
    net: i64,
    tax: i64,
    withheld: i64,
    refunded: i64,
    note: Option<String>,
    reason: Option<String>,
    has_bill: bool,
    created_by_name: Option<String>,
    created_at: DateTime<Utc>,
    matches: i64,
}

impl TryFrom<PaymentRow> for IspPayment {
    type Error = sqlx::Error;

    fn try_from(row: PaymentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            status: parse_stored(&row.status)?,
            isp_id: row.isp_id,
            isp_name: row.isp_name,
            summary: row.summary,
            places: row.places,
            line_count: row.line_count,
            paid_on: row.paid_on,
            method: row.method.as_deref().map(parse_stored).transpose()?,
            reference: row.reference,
            bill_number: row.bill_number,
            billed_on: row.billed_on,
            currency: row.currency,
            net: row.net,
            tax: row.tax,
            withheld: row.withheld,
            refunded: row.refunded,
            note: row.note,
            reason: row.reason,
            has_bill: row.has_bill,
            created_by_name: row.created_by_name,
            created_at: row.created_at,
        })
    }
}

/// Lists payments, newest first, and counts how many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &IspPaymentFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<IspPayment>, i64)> {
    let rows = select(conn, None, filter, page).await?;
    let total = rows.first().map_or(0, |row| row.matches);
    let payments = rows
        .into_iter()
        .map(IspPayment::try_from)
        .collect::<Result<_, _>>()?;
    Ok((payments, total))
}

/// Loads payments that match.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &IspPaymentFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<PaymentRow>> {
    sqlx::query_as!(
        PaymentRow,
        r#"WITH lines AS (
               SELECT isp_payment_lines.payment_id, isp_payment_lines.id, isp_payment_lines.net,
                      isp_payment_lines.tax, charges.type_id, charges.link_id,
                      coalesce(charges.description, types.label) AS description,
                      projects.id AS project_id,
                      concat_ws(', ', projects.name, locations.name) AS place,
                      links.code AS link_code
               FROM isp_payment_lines
               JOIN charges ON charges.id = isp_payment_lines.charge_id
               JOIN list_options AS types ON types.id = charges.type_id
               LEFT JOIN links ON links.id = charges.link_id
               LEFT JOIN locations
                   ON locations.id = coalesce(charges.location_id, links.location_id)
               JOIN projects ON projects.id = coalesce(charges.project_id, locations.project_id)
               WHERE $1::uuid IS NULL OR isp_payment_lines.payment_id = $1
           ), sums AS (
               SELECT payment_id, count(*) AS line_count, sum(net)::bigint AS net,
                      sum(tax)::bigint AS tax,
                      string_agg(DISTINCT description, ', ') AS summary,
                      string_agg(DISTINCT place, '; ') AS places,
                      string_agg(link_code, ' ') AS link_codes,
                      array_agg(project_id) AS project_ids, array_agg(link_id) AS link_ids,
                      array_agg(type_id) AS type_ids
               FROM lines GROUP BY payment_id
           ), known AS (
               SELECT isp_payments.*, isps.name AS isp_name, users.full_name AS created_by_name,
                      sums.line_count, sums.net, sums.tax, sums.summary, sums.places,
                      sums.link_codes, sums.project_ids, sums.link_ids, sums.type_ids,
                      (SELECT coalesce(sum(isp_refunds.amount), 0)::bigint FROM isp_refunds
                       JOIN isp_payment_lines ON isp_payment_lines.id = isp_refunds.line_id
                       WHERE isp_payment_lines.payment_id = isp_payments.id
                         AND isp_refunds.status = 'received') AS refunded,
                      EXISTS (SELECT 1 FROM files
                              JOIN list_options ON list_options.id = files.type_id
                              WHERE files.isp_payment_id = isp_payments.id
                                AND list_options.meaning = 'isp_bill') AS has_bill
               FROM isp_payments
               JOIN sums ON sums.payment_id = isp_payments.id
               LEFT JOIN isps ON isps.id = isp_payments.isp_id
               LEFT JOIN users ON users.id = isp_payments.created_by
           )
           SELECT id AS "id!", status AS "status!", isp_id, isp_name AS "isp_name?",
                  summary AS "summary!", places AS "places!", line_count AS "line_count!",
                  paid_on AS "paid_on!", method, reference, bill_number, billed_on,
                  currency AS "currency!", net AS "net!", tax AS "tax!",
                  withheld AS "withheld!", refunded AS "refunded!", note, reason,
                  has_bill AS "has_bill!", created_by_name AS "created_by_name?",
                  created_at AS "created_at!", count(*) OVER () AS "matches!"
           FROM known
           WHERE ($2::text IS NULL OR strpos(lower(concat_ws(' ', reference, bill_number,
                      isp_name, summary, places, link_codes)), lower($2)) > 0)
             AND ($3::text IS NULL OR status = $3)
             AND ($4::uuid IS NULL OR isp_id = $4)
             AND ($5::uuid IS NULL OR $5 = ANY (project_ids))
             AND ($6::uuid IS NULL OR $6 = ANY (link_ids))
             AND ($7::uuid IS NULL OR $7 = ANY (type_ids))
             AND ($8::date IS NULL OR paid_on >= $8)
             AND ($9::date IS NULL OR paid_on <= $9)
             AND (NOT $10::boolean OR (status = 'paid' AND NOT has_bill))
           ORDER BY paid_on DESC, created_at DESC, id
           LIMIT $11 OFFSET $12"#,
        id,
        filter.search,
        filter.status.map(IspPaymentStatus::as_str),
        filter.isp_id,
        filter.project_id,
        filter.link_id,
        filter.type_id,
        filter.from,
        filter.to,
        filter.is_bill_missing,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await
}

/// Loads a payment with everything about it.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<IspPaymentDetails>> {
    let first = PageRequest::new(None, None);
    let filter = IspPaymentFilter::default();
    let Some(row) = select(&mut *conn, Some(id), &filter, first).await?.pop() else {
        return Ok(None);
    };
    Ok(Some(IspPaymentDetails {
        payment: row.try_into()?,
        lines: isp_payment_lines::list(&mut *conn, id).await?,
        refunds: {
            let filter = IspRefundFilter {
                payment_id: Some(id),
                ..IspRefundFilter::default()
            };
            isp_refunds::list(conn, &filter, PageRequest::new(None, Some(100)))
                .await?
                .0
        },
    }))
}

/// Makes others who change this payment or its refunds wait until this transaction
/// ends.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("SELECT id FROM isp_payments WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(conn)
        .await?;
    Ok(())
}

/// Stores a new payment without its lines.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    currency: &str,
    input: &IspPaymentInput,
    created_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO isp_payments
             (id, isp_id, status, paid_on, method, reference, bill_number, billed_on, currency,
              withheld, note, created_by)
         VALUES ($1, $2, 'paid', $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        id,
        input.isp_id,
        input.paid_on,
        input.method.as_str(),
        input.reference,
        input.bill_number,
        input.billed_on,
        currency,
        input.withheld,
        input.note,
        created_by
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// A note that something needs no payment.
pub struct NewWaiver<'a> {
    /// Its id.
    pub id: Uuid,
    /// The ISP, if it is known.
    pub isp_id: Option<Uuid>,
    /// Currency of the costs.
    pub currency: &'a str,
    /// Why.
    pub reason: &'a str,
    /// Today.
    pub day: NaiveDate,
    /// Who decided it.
    pub created_by: Uuid,
}

/// Stores that there was nothing to pay, without its lines.
pub async fn insert_waiver(conn: &mut PgConnection, new: NewWaiver<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO isp_payments (id, isp_id, status, paid_on, currency, reason, created_by)
         VALUES ($1, $2, 'waived', $3, $4, $5, $6)",
        new.id,
        new.isp_id,
        new.day,
        new.currency,
        new.reason,
        new.created_by
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed payment without its lines. Who was paid stays.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &IspPaymentInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isp_payments
         SET paid_on = $2, method = $3, reference = $4, bill_number = $5, billed_on = $6,
             withheld = $7, note = $8
         WHERE id = $1",
        id,
        input.paid_on,
        input.method.as_str(),
        input.reference,
        input.bill_number,
        input.billed_on,
        input.withheld,
        input.note
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that a payment does not count.
pub async fn reject(conn: &mut PgConnection, id: Uuid, reason: &str) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isp_payments SET status = 'rejected', reason = $2 WHERE id = $1",
        id,
        reason
    )
    .execute(conn)
    .await?;
    Ok(())
}
