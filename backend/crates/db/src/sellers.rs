//! The `sellers` table.

use domain::sellers::{Seller, SellerInput};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists our registrations, the default one first.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<Seller>> {
    select(conn, None).await
}

/// Loads one seller.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Seller>> {
    Ok(select(conn, Some(id)).await?.pop())
}

/// Loads sellers. With `id`, only that one.
async fn select(conn: &mut PgConnection, id: Option<Uuid>) -> sqlx::Result<Vec<Seller>> {
    let rows = sqlx::query!(
        "SELECT id, legal_name, tax_number, address, city, country_code, region_code, postal_code,
                email, phone, payment_details, zero_rated_note, footer, invoice_prefix,
                credit_prefix, is_default
         FROM sellers
         WHERE $1::uuid IS NULL OR id = $1
         ORDER BY is_default DESC, lower(legal_name), id",
        id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Seller {
            id: row.id,
            details: SellerInput {
                legal_name: row.legal_name,
                tax_number: row.tax_number,
                address: row.address,
                city: row.city,
                country_code: row.country_code,
                region_code: row.region_code,
                postal_code: row.postal_code,
                email: row.email,
                phone: row.phone,
                payment_details: row.payment_details,
                zero_rated_note: row.zero_rated_note,
                footer: row.footer,
                invoice_prefix: row.invoice_prefix,
                credit_prefix: row.credit_prefix,
                is_default: row.is_default,
            },
        })
        .collect())
}

/// Makes no seller the default one. Call it before storing a new default,
/// because there can only be one.
pub async fn clear_default(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("UPDATE sellers SET is_default = FALSE WHERE is_default")
        .execute(conn)
        .await?;
    Ok(())
}

/// Stores a new seller.
pub async fn insert(conn: &mut PgConnection, id: Uuid, input: &SellerInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO sellers
             (id, legal_name, tax_number, address, city, country_code, region_code, postal_code,
              email, phone, payment_details, zero_rated_note, footer, invoice_prefix,
              credit_prefix, is_default)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
        id,
        input.legal_name,
        input.tax_number,
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.email,
        input.phone,
        input.payment_details,
        input.zero_rated_note,
        input.footer,
        input.invoice_prefix,
        input.credit_prefix,
        input.is_default
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed seller.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &SellerInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE sellers
         SET legal_name = $2, tax_number = $3, address = $4, city = $5, country_code = $6,
             region_code = $7, postal_code = $8, email = $9, phone = $10, payment_details = $11,
             zero_rated_note = $12, footer = $13, invoice_prefix = $14, credit_prefix = $15,
             is_default = $16
         WHERE id = $1",
        id,
        input.legal_name,
        input.tax_number,
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.email,
        input.phone,
        input.payment_details,
        input.zero_rated_note,
        input.footer,
        input.invoice_prefix,
        input.credit_prefix,
        input.is_default
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a seller. Fails if an invoice or a billing profile names it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sellers WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
