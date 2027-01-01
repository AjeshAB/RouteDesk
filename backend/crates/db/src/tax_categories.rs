//! The `tax_categories` and `tax_rates` tables.

use std::collections::HashMap;

use domain::tax::{RateSetInput, TaxCategory, TaxCategoryInput, TaxRate};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Lists tax categories with their rates, newest set first.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TaxCategory>> {
    select(conn, None).await
}

/// Loads one tax category with its rates.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<TaxCategory>> {
    Ok(select(conn, Some(id)).await?.pop())
}

/// Loads tax categories. With `id`, only that one.
async fn select(conn: &mut PgConnection, id: Option<Uuid>) -> sqlx::Result<Vec<TaxCategory>> {
    let categories = sqlx::query!(
        "SELECT id, country_code, name, service_code, place_rule, is_active
         FROM tax_categories
         WHERE $1::uuid IS NULL OR id = $1
         ORDER BY country_code, lower(name)",
        id
    )
    .fetch_all(&mut *conn)
    .await?;
    let rates = sqlx::query!(
        "SELECT category_id, valid_from, situation, name, rate_bp
         FROM tax_rates
         WHERE $1::uuid IS NULL OR category_id = $1
         ORDER BY valid_from DESC, situation, position",
        id
    )
    .fetch_all(conn)
    .await?;

    let mut by_category: HashMap<Uuid, Vec<TaxRate>> = HashMap::new();
    for row in rates {
        by_category
            .entry(row.category_id)
            .or_default()
            .push(TaxRate {
                valid_from: row.valid_from,
                situation: parse_stored(&row.situation)?,
                name: row.name,
                rate_bp: row.rate_bp,
            });
    }
    categories
        .into_iter()
        .map(|row| {
            Ok(TaxCategory {
                rates: by_category.remove(&row.id).unwrap_or_default(),
                id: row.id,
                country_code: row.country_code,
                name: row.name,
                service_code: row.service_code,
                place_rule: parse_stored(&row.place_rule)?,
                is_active: row.is_active,
            })
        })
        .collect()
}

/// Stores a new tax category.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TaxCategoryInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO tax_categories (id, country_code, name, service_code, place_rule, is_active)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        input.country_code,
        input.name,
        input.service_code,
        input.place_rule.as_str(),
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed tax category. Its country stays.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TaxCategoryInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tax_categories
         SET name = $2, service_code = $3, place_rule = $4, is_active = $5
         WHERE id = $1",
        id,
        input.name,
        input.service_code,
        input.place_rule.as_str(),
        input.is_active
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores the set of rates that starts on a day, in place of an earlier one for
/// the same day.
pub async fn replace_rates(
    conn: &mut PgConnection,
    category_id: Uuid,
    set: &RateSetInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM tax_rates WHERE category_id = $1 AND valid_from = $2",
        category_id,
        set.valid_from
    )
    .execute(&mut *conn)
    .await?;
    let situations: Vec<String> = set
        .rates
        .iter()
        .map(|rate| rate.situation.as_str().to_owned())
        .collect();
    let names: Vec<String> = set.rates.iter().map(|rate| rate.name.clone()).collect();
    let rates: Vec<i32> = set.rates.iter().map(|rate| rate.rate_bp).collect();
    sqlx::query!(
        "INSERT INTO tax_rates (category_id, valid_from, situation, position, name, rate_bp)
         SELECT $1, $2, situation, position, name, rate_bp
         FROM unnest($3::text[], $4::text[], $5::int[])
              WITH ORDINALITY AS rate (situation, name, rate_bp, position)",
        category_id,
        set.valid_from,
        &situations,
        &names,
        &rates
    )
    .execute(conn)
    .await?;
    Ok(())
}
