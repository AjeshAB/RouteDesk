//! The `locations` table.

use chrono::{DateTime, Utc};
use domain::{
    fields::Details,
    locations::{Location, LocationFilter, LocationInput},
    shared::PageRequest,
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `locations` row with the names of what it refers to.
struct LocationRow {
    id: Uuid,
    code: String,
    project_id: Uuid,
    project_name: String,
    billing_profile_id: Option<Uuid>,
    billing_profile_name: Option<String>,
    name: String,
    type_id: Option<Uuid>,
    type_name: Option<String>,
    product_id: Option<Uuid>,
    product_name: Option<String>,
    status: String,
    address: Option<String>,
    city: Option<String>,
    country_code: String,
    region_code: Option<String>,
    region_name: Option<String>,
    postal_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    details: Json<Details>,
    created_at: DateTime<Utc>,
    link_count: i64,
    total: i64,
}

impl TryFrom<LocationRow> for Location {
    type Error = sqlx::Error;

    fn try_from(row: LocationRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            project_id: row.project_id,
            project_name: row.project_name,
            billing_profile_id: row.billing_profile_id,
            billing_profile_name: row.billing_profile_name,
            name: row.name,
            type_id: row.type_id,
            type_name: row.type_name,
            product_id: row.product_id,
            product_name: row.product_name,
            status: parse_stored(&row.status)?,
            address: row.address,
            city: row.city,
            country_code: row.country_code,
            region_code: row.region_code,
            region_name: row.region_name,
            postal_code: row.postal_code,
            latitude: row.latitude,
            longitude: row.longitude,
            details: row.details.0,
            link_count: row.link_count,
            created_at: row.created_at,
        })
    }
}

/// Lists locations by project and name, and counts how many there are on all
/// pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &LocationFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Location>, i64)> {
    let rows = select(conn, None, filter, page).await?;
    let total = rows.first().map_or(0, |row| row.total);
    let locations = rows
        .into_iter()
        .map(Location::try_from)
        .collect::<Result<_, _>>()?;
    Ok((locations, total))
}

/// Loads one location, if the given customer login can see it.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
    visible_to: Option<Uuid>,
) -> sqlx::Result<Option<Location>> {
    let filter = LocationFilter {
        visible_to,
        ..LocationFilter::default()
    };
    select(conn, Some(id), &filter, PageRequest::new(None, None))
        .await?
        .pop()
        .map(Location::try_from)
        .transpose()
}

/// Holds a location until the transaction ends, so that changes to its links
/// happen one after the other. Returns whether it exists.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<bool> {
    let found = sqlx::query_scalar!("SELECT id FROM locations WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(conn)
        .await?;
    Ok(found.is_some())
}

/// Loads locations that match.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &LocationFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<LocationRow>> {
    sqlx::query_as!(
        LocationRow,
        r#"SELECT locations.id, locations.code, locations.project_id,
                  projects.name AS project_name, locations.billing_profile_id,
                  billing_profiles.legal_name AS "billing_profile_name?", locations.name,
                  locations.type_id, types.label AS "type_name?",
                  locations.product_id, products.label AS "product_name?",
                  locations.status, locations.address, locations.city, locations.country_code,
                  locations.region_code, regions.name AS "region_name?", locations.postal_code,
                  locations.latitude, locations.longitude,
                  locations.details AS "details: Json<Details>", locations.created_at,
                  (SELECT count(*) FROM links WHERE location_id = locations.id) AS "link_count!",
                  count(*) OVER () AS "total!"
           FROM locations
           JOIN projects ON projects.id = locations.project_id
           LEFT JOIN billing_profiles ON billing_profiles.id = locations.billing_profile_id
           LEFT JOIN list_options AS types ON types.id = locations.type_id
           LEFT JOIN list_options AS products ON products.id = locations.product_id
           LEFT JOIN regions ON regions.country_code = locations.country_code
                            AND regions.code = locations.region_code
           WHERE ($1::uuid IS NULL OR locations.id = $1)
             AND ($2::text IS NULL OR strpos(
                  lower(concat_ws(' ', locations.name, locations.code, locations.city,
                                  locations.address, projects.name,
                                  locations.details ->> 'site_id')), lower($2)) > 0)
             AND ($3::uuid IS NULL OR locations.project_id = $3)
             AND ($4::text IS NULL OR locations.status = $4)
             AND ($5::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_projects
                  WHERE user_id = $5 AND project_id = locations.project_id))
           ORDER BY lower(projects.name), lower(locations.name), locations.id
           LIMIT $6 OFFSET $7"#,
        id,
        filter.search,
        filter.project_id,
        filter.status.map(|status| status.as_str()),
        filter.visible_to,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await
}

/// Stores a new location.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    project_id: Uuid,
    input: &LocationInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO locations
             (id, project_id, billing_profile_id, name, type_id, product_id, status, address, city,
              country_code, region_code, postal_code, latitude, longitude, details)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
        id,
        project_id,
        input.billing_profile_id,
        input.name,
        input.type_id,
        input.product_id,
        input.status.as_str(),
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.latitude,
        input.longitude,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed location.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &LocationInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE locations
         SET billing_profile_id = $2, name = $3, type_id = $4, product_id = $5, status = $6,
             address = $7, city = $8, country_code = $9, region_code = $10, postal_code = $11,
             latitude = $12, longitude = $13, details = $14, updated_at = now()
         WHERE id = $1",
        id,
        input.billing_profile_id,
        input.name,
        input.type_id,
        input.product_id,
        input.status.as_str(),
        input.address,
        input.city,
        input.country_code,
        input.region_code,
        input.postal_code,
        input.latitude,
        input.longitude,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a location with its contacts. Fails if it still has links.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM locations WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The time zone that a location is in.
pub async fn time_zone(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<String> {
    sqlx::query_scalar!(
        "SELECT countries.time_zone FROM locations
         JOIN countries ON countries.code = locations.country_code WHERE locations.id = $1",
        id
    )
    .fetch_one(conn)
    .await
}
