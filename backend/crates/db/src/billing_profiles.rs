//! The `billing_profiles` table.

use domain::{
    charges::BillingRules,
    fields::Details,
    projects::{BillingProfile, BillingProfileInput},
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists the billing profiles of a project, by name.
pub async fn list(conn: &mut PgConnection, project_id: Uuid) -> sqlx::Result<Vec<BillingProfile>> {
    select(conn, None, Some(project_id)).await
}

/// Loads one billing profile.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<BillingProfile>> {
    Ok(select(conn, Some(id), None).await?.pop())
}

/// Loads one billing profile or those of one project.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    project_id: Option<Uuid>,
) -> sqlx::Result<Vec<BillingProfile>> {
    let rows = sqlx::query!(
        r#"SELECT id, project_id, legal_name, tax_number, address, city, country_code,
                  region_code, postal_code, currency, invoice_emails,
                  is_default, seller_id, is_zero_rated, invoice_day, part_period, due_days,
                  grouping, is_auto_issue,
                  details AS "details: Json<Details>"
           FROM billing_profiles
           WHERE ($1::uuid IS NULL OR id = $1) AND ($2::uuid IS NULL OR project_id = $2)
           ORDER BY lower(legal_name), id"#,
        id,
        project_id
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(BillingProfile {
                id: row.id,
                project_id: row.project_id,
                legal_name: row.legal_name,
                tax_number: row.tax_number,
                address: row.address,
                city: row.city,
                country_code: row.country_code,
                region_code: row.region_code,
                postal_code: row.postal_code,
                currency: row.currency,
                invoice_emails: row.invoice_emails,
                rules: BillingRules {
                    is_default: row.is_default,
                    seller_id: row.seller_id,
                    is_zero_rated: row.is_zero_rated,
                    invoice_day: row.invoice_day,
                    part_period: parse_stored(&row.part_period)?,
                    due_days: row.due_days,
                    grouping: parse_stored(&row.grouping)?,
                    is_auto_issue: row.is_auto_issue,
                },
                details: row.details.0,
            })
        })
        .collect()
}

/// Makes no billing profile of a project the default one. Call it before storing
/// a new default, because there can only be one.
pub async fn clear_default(conn: &mut PgConnection, project_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE billing_profiles SET is_default = FALSE WHERE project_id = $1 AND is_default",
        project_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a new billing profile.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    project_id: Uuid,
    input: &BillingProfileInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO billing_profiles
             (id, project_id, legal_name, tax_number, address, city, country_code, region_code,
              postal_code, currency, invoice_emails, details, is_default, seller_id, is_zero_rated,
              invoice_day, part_period, due_days, grouping, is_auto_issue)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18,
                 $19, $20)",
        id,
        project_id,
        input.legal_name,
        input.tax_number,
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.currency,
        &input.invoice_emails,
        Json(&input.details) as _,
        input.rules.is_default,
        input.rules.seller_id,
        input.rules.is_zero_rated,
        input.rules.invoice_day,
        input.rules.part_period.as_str(),
        input.rules.due_days,
        input.rules.grouping.as_str(),
        input.rules.is_auto_issue
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed billing profile.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &BillingProfileInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE billing_profiles
         SET legal_name = $2, tax_number = $3, address = $4, city = $5, country_code = $6,
             region_code = $7, postal_code = $8, currency = $9, invoice_emails = $10,
             details = $11, is_default = $12, seller_id = $13, is_zero_rated = $14,
             invoice_day = $15, part_period = $16, due_days = $17, grouping = $18,
             is_auto_issue = $19
         WHERE id = $1",
        id,
        input.legal_name,
        input.tax_number,
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.currency,
        &input.invoice_emails,
        Json(&input.details) as _,
        input.rules.is_default,
        input.rules.seller_id,
        input.rules.is_zero_rated,
        input.rules.invoice_day,
        input.rules.part_period.as_str(),
        input.rules.due_days,
        input.rules.grouping.as_str(),
        input.rules.is_auto_issue
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a billing profile. Fails if a location uses it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM billing_profiles WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
