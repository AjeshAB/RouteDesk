//! The `countries` and `regions` tables.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use domain::places::{Country, Region};
use sqlx::PgConnection;

/// Lists countries by name, each with its states.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<Country>> {
    select(conn, None).await
}

/// Loads one country with its states.
pub async fn find(conn: &mut PgConnection, code: &str) -> sqlx::Result<Option<Country>> {
    Ok(select(conn, Some(code)).await?.pop())
}

/// Whether a tax number has the format its country prescribes. The pattern is
/// part of the country's data, so the database applies it.
pub async fn tax_number_fits(
    conn: &mut PgConnection,
    country: &Country,
    tax_number: &str,
) -> sqlx::Result<bool> {
    let Some(pattern) = &country.tax_number_pattern else {
        return Ok(true);
    };
    sqlx::query_scalar!(
        r#"SELECT $1::text ~ $2::text AS "fits!""#,
        tax_number,
        pattern
    )
    .fetch_one(conn)
    .await
}

/// Which day it is in a country right now.
pub async fn today(conn: &mut PgConnection, country: &Country) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(
        r#"SELECT (now() AT TIME ZONE $1::text)::date AS "today!""#,
        country.time_zone
    )
    .fetch_one(conn)
    .await
}

/// What the clock shows in a country right now.
pub async fn local_time(conn: &mut PgConnection, country: &Country) -> sqlx::Result<NaiveDateTime> {
    sqlx::query_scalar!(
        r#"SELECT (now() AT TIME ZONE $1::text) AS "now!""#,
        country.time_zone
    )
    .fetch_one(conn)
    .await
}

/// Loads countries. With `code`, only that one.
async fn select(conn: &mut PgConnection, code: Option<&str>) -> sqlx::Result<Vec<Country>> {
    let countries = sqlx::query!(
        "SELECT code, name, currency, tax_number_label, tax_number_pattern,
                time_zone, fiscal_year_start_month
         FROM countries
         WHERE $1::text IS NULL OR code = $1
         ORDER BY name",
        code
    )
    .fetch_all(&mut *conn)
    .await?;
    let regions = sqlx::query!(
        "SELECT country_code, code, name, tax_prefix, is_territory FROM regions
         WHERE $1::text IS NULL OR country_code = $1
         ORDER BY name",
        code
    )
    .fetch_all(conn)
    .await?;

    let mut by_country: HashMap<String, Vec<Region>> = HashMap::new();
    for row in regions {
        by_country
            .entry(row.country_code)
            .or_default()
            .push(Region {
                code: row.code,
                name: row.name,
                tax_prefix: row.tax_prefix,
                is_territory: row.is_territory,
            });
    }
    Ok(countries
        .into_iter()
        .map(|row| Country {
            regions: by_country.remove(&row.code).unwrap_or_default(),
            code: row.code,
            name: row.name,
            currency: row.currency,
            tax_number_label: row.tax_number_label,
            tax_number_pattern: row.tax_number_pattern,
            time_zone: row.time_zone,
            fiscal_year_start_month: row.fiscal_year_start_month.unsigned_abs(),
        })
        .collect())
}
