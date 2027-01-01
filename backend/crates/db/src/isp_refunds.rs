//! The `isp_refunds` table.

use domain::{
    isp_payments::{IspRefund, IspRefundFilter, IspRefundInput, IspRefundStatus},
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists refunds, newest request first, and counts how many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &IspRefundFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<IspRefund>, i64)> {
    select(conn, None, filter, page).await
}

/// Loads one refund.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<IspRefund>> {
    let filter = IspRefundFilter::default();
    let (mut found, _) = select(conn, Some(id), &filter, PageRequest::new(None, None)).await?;
    Ok(found.pop())
}

async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &IspRefundFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<IspRefund>, i64)> {
    let rows = sqlx::query!(
        r#"WITH known AS (
               SELECT isp_refunds.*, lines.payment_id, isp_payments.isp_id,
                      isp_payments.currency, isps.name AS isp_name,
                      concat_ws(', ', projects.name, locations.name, links.code) AS place,
                      coalesce(charges.description, types.label) AS description
               FROM isp_refunds
               JOIN isp_payment_lines AS lines ON lines.id = isp_refunds.line_id
               JOIN isp_payments ON isp_payments.id = lines.payment_id
               LEFT JOIN isps ON isps.id = isp_payments.isp_id
               JOIN charges ON charges.id = lines.charge_id
               JOIN list_options AS types ON types.id = charges.type_id
               LEFT JOIN links ON links.id = charges.link_id
               LEFT JOIN locations
                   ON locations.id = coalesce(charges.location_id, links.location_id)
               JOIN projects ON projects.id = coalesce(charges.project_id, locations.project_id)
           )
           SELECT id AS "id!", payment_id AS "payment_id!", line_id AS "line_id!",
                  isp_name AS "isp_name?", place AS "place!", description AS "description!",
                  currency AS "currency!", created_at AS "created_at!", status AS "status!",
                  requested_on AS "requested_on!", amount AS "amount!", reason AS "reason!",
                  settled_on, reference, count(*) OVER () AS "matches!"
           FROM known
           WHERE ($1::uuid IS NULL OR id = $1)
             AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', reason, reference, isp_name,
                                                             place, description)), lower($2)) > 0)
             AND ($3::text IS NULL OR status = $3)
             AND ($4::uuid IS NULL OR isp_id = $4)
             AND ($5::uuid IS NULL OR payment_id = $5)
           ORDER BY requested_on DESC, created_at DESC, id
           LIMIT $6 OFFSET $7"#,
        id,
        filter.search,
        filter.status.map(IspRefundStatus::as_str),
        filter.isp_id,
        filter.payment_id,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.matches);
    let refunds = rows
        .into_iter()
        .map(|row| {
            Ok(IspRefund {
                id: row.id,
                payment_id: row.payment_id,
                line_id: row.line_id,
                isp_name: row.isp_name,
                place: row.place,
                description: row.description,
                currency: row.currency,
                created_at: row.created_at,
                details: IspRefundInput {
                    status: parse_stored(&row.status)?,
                    requested_on: row.requested_on,
                    amount: row.amount,
                    reason: row.reason,
                    settled_on: row.settled_on,
                    reference: row.reference,
                },
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok((refunds, total))
}

/// Stores a new refund for a line of a payment.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    line_id: Uuid,
    input: &IspRefundInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO isp_refunds
             (id, line_id, status, requested_on, amount, reason, settled_on, reference)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        id,
        line_id,
        input.status.as_str(),
        input.requested_on,
        input.amount,
        input.reason,
        input.settled_on,
        input.reference
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed refund.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &IspRefundInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isp_refunds
         SET status = $2, requested_on = $3, amount = $4, reason = $5, settled_on = $6,
             reference = $7
         WHERE id = $1",
        id,
        input.status.as_str(),
        input.requested_on,
        input.amount,
        input.reason,
        input.settled_on,
        input.reference
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a refund that was entered by mistake.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM isp_refunds WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
