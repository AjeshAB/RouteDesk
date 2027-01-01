//! The `invoice_lines` and `invoice_line_taxes` tables.

use std::collections::HashMap;

use domain::invoices::{InvoiceLine, LineTax, NewInvoiceLine};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists the lines of an invoice in their order, each with its taxes.
pub async fn list(conn: &mut PgConnection, invoice_id: Uuid) -> sqlx::Result<Vec<InvoiceLine>> {
    let lines = sqlx::query!(
        r#"SELECT id, charge_id, tax_category_id, description, place, service_code, period_start,
                  period_end, unit_price, quantity_milli, discount_bp, net,
                  (SELECT coalesce(sum(credits.net), 0)::bigint FROM invoice_lines AS credits
                   WHERE credits.corrects_id = invoice_lines.id) AS "credited!"
           FROM invoice_lines
           WHERE invoice_id = $1
           ORDER BY position"#,
        invoice_id
    )
    .fetch_all(&mut *conn)
    .await?;
    let taxes = sqlx::query!(
        "SELECT line_id, name, rate_bp, amount
         FROM invoice_line_taxes
         JOIN invoice_lines ON invoice_lines.id = invoice_line_taxes.line_id
         WHERE invoice_id = $1
         ORDER BY invoice_line_taxes.position",
        invoice_id
    )
    .fetch_all(conn)
    .await?;

    let mut by_line: HashMap<Uuid, Vec<LineTax>> = HashMap::new();
    for row in taxes {
        by_line.entry(row.line_id).or_default().push(LineTax {
            name: row.name,
            rate_bp: row.rate_bp,
            amount: row.amount,
        });
    }
    Ok(lines
        .into_iter()
        .map(|row| InvoiceLine {
            taxes: by_line.remove(&row.id).unwrap_or_default(),
            id: row.id,
            charge_id: row.charge_id,
            tax_category_id: row.tax_category_id,
            description: row.description,
            place: row.place,
            service_code: row.service_code,
            period_start: row.period_start,
            period_end: row.period_end,
            unit_price: row.unit_price,
            quantity_milli: row.quantity_milli,
            discount_bp: row.discount_bp,
            net: row.net,
            credited: row.credited,
        })
        .collect())
}

/// What credit notes took back of each tax on a line, in the order of its taxes.
pub async fn credited_taxes(conn: &mut PgConnection, line_id: Uuid) -> sqlx::Result<Vec<i64>> {
    sqlx::query_scalar!(
        r#"SELECT sum(amount)::bigint AS "amount!"
           FROM invoice_line_taxes
           JOIN invoice_lines ON invoice_lines.id = invoice_line_taxes.line_id
           WHERE invoice_lines.corrects_id = $1
           GROUP BY invoice_line_taxes.position
           ORDER BY invoice_line_taxes.position"#,
        line_id
    )
    .fetch_all(conn)
    .await
}

/// Stores a line with its taxes.
pub async fn insert(
    conn: &mut PgConnection,
    invoice_id: Uuid,
    position: i32,
    line: &NewInvoiceLine,
) -> sqlx::Result<()> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO invoice_lines
             (id, invoice_id, position, charge_id, corrects_id, tax_category_id, description, place,
              service_code, period_start, period_end, unit_price, quantity_milli, discount_bp, net,
              holds_period)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
        id,
        invoice_id,
        position,
        line.charge_id,
        line.corrects_id,
        line.tax_category_id,
        line.description,
        line.place,
        line.service_code,
        line.period_start,
        line.period_end,
        line.unit_price,
        line.quantity_milli,
        line.discount_bp,
        line.net,
        line.holds_period
    )
    .execute(&mut *conn)
    .await?;
    insert_taxes(conn, id, &line.taxes).await
}

/// Puts other taxes and another service code on a line of a draft.
pub async fn replace_taxes(
    conn: &mut PgConnection,
    line_id: Uuid,
    service_code: Option<&str>,
    taxes: &[LineTax],
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE invoice_lines SET service_code = $2 WHERE id = $1",
        line_id,
        service_code
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!("DELETE FROM invoice_line_taxes WHERE line_id = $1", line_id)
        .execute(&mut *conn)
        .await?;
    insert_taxes(conn, line_id, taxes).await
}

/// Gives the period of a line back, so that it can be invoiced again.
pub async fn release_period(conn: &mut PgConnection, line_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE invoice_lines SET holds_period = FALSE WHERE id = $1",
        line_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

async fn insert_taxes(
    conn: &mut PgConnection,
    line_id: Uuid,
    taxes: &[LineTax],
) -> sqlx::Result<()> {
    for (position, tax) in (1..).zip(taxes) {
        sqlx::query!(
            "INSERT INTO invoice_line_taxes (line_id, position, name, rate_bp, amount)
             VALUES ($1, $2, $3, $4, $5)",
            line_id,
            position,
            tax.name,
            tax.rate_bp,
            tax.amount
        )
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
