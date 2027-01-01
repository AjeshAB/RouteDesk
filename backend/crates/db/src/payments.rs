//! The `payments` table.

use domain::invoices::{Payment, PaymentInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists the payments for an invoice, oldest first.
pub async fn list(conn: &mut PgConnection, invoice_id: Uuid) -> sqlx::Result<Vec<Payment>> {
    select(conn, None, Some(invoice_id)).await
}

/// Loads one payment.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Payment>> {
    Ok(select(conn, Some(id), None).await?.pop())
}

/// Loads one payment or those for one invoice.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    invoice_id: Option<Uuid>,
) -> sqlx::Result<Vec<Payment>> {
    sqlx::query!(
        "SELECT id, invoice_id, paid_on, method, reference, amount, withheld, note
         FROM payments
         WHERE ($1::uuid IS NULL OR id = $1) AND ($2::uuid IS NULL OR invoice_id = $2)
         ORDER BY paid_on, created_at",
        id,
        invoice_id
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(Payment {
            id: row.id,
            invoice_id: row.invoice_id,
            details: PaymentInput {
                paid_on: row.paid_on,
                method: parse_stored(&row.method)?,
                reference: row.reference,
                amount: row.amount,
                withheld: row.withheld,
                note: row.note,
            },
        })
    })
    .collect()
}

/// Stores a new payment.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    invoice_id: Uuid,
    input: &PaymentInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO payments (id, invoice_id, paid_on, method, reference, amount, withheld, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        id,
        invoice_id,
        input.paid_on,
        input.method.as_str(),
        input.reference,
        input.amount,
        input.withheld,
        input.note
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a payment that was entered by mistake.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM payments WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
