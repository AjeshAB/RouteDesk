//! The `links` table.

use chrono::{DateTime, NaiveDate, Utc};
use domain::{
    fields::Details,
    links::{Link, LinkFilter, LinkInput, Stage},
    shared::PageRequest,
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `links` row with the names of what it refers to.
struct LinkRow {
    id: Uuid,
    code: String,
    project_id: Uuid,
    project_name: String,
    location_id: Uuid,
    location_name: String,
    isp_id: Uuid,
    isp_name: String,
    role_id: Option<Uuid>,
    role_name: Option<String>,
    connection_type_id: Option<Uuid>,
    connection_type_name: Option<String>,
    circuit_id: Option<String>,
    download_mbps: Option<i32>,
    upload_mbps: Option<i32>,
    stage: String,
    live_on: Option<NaiveDate>,
    terminated_on: Option<NaiveDate>,
    details: Json<Details>,
    created_at: DateTime<Utc>,
    total: i64,
}

impl TryFrom<LinkRow> for Link {
    type Error = sqlx::Error;

    fn try_from(row: LinkRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            project_id: row.project_id,
            project_name: row.project_name,
            location_id: row.location_id,
            location_name: row.location_name,
            isp_id: row.isp_id,
            isp_name: row.isp_name,
            role_id: row.role_id,
            role_name: row.role_name,
            connection_type_id: row.connection_type_id,
            connection_type_name: row.connection_type_name,
            circuit_id: row.circuit_id,
            download_mbps: row.download_mbps,
            upload_mbps: row.upload_mbps,
            stage: parse_stored(&row.stage)?,
            live_on: row.live_on,
            terminated_on: row.terminated_on,
            details: row.details.0,
            created_at: row.created_at,
        })
    }
}

/// Lists links by project, location and role, and counts how many there are on
/// all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &LinkFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Link>, i64)> {
    let rows = select(conn, None, filter, page).await?;
    let total = rows.first().map_or(0, |row| row.total);
    let links = rows
        .into_iter()
        .map(Link::try_from)
        .collect::<Result<_, _>>()?;
    Ok((links, total))
}

/// Loads one link, if the given customer login can see it.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
    visible_to: Option<Uuid>,
) -> sqlx::Result<Option<Link>> {
    let filter = LinkFilter {
        visible_to,
        ..LinkFilter::default()
    };
    select(conn, Some(id), &filter, PageRequest::new(None, None))
        .await?
        .pop()
        .map(Link::try_from)
        .transpose()
}

/// Loads links that match.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &LinkFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<LinkRow>> {
    sqlx::query_as!(
        LinkRow,
        r#"SELECT links.id, links.code, locations.project_id, projects.name AS project_name,
                  links.location_id, locations.name AS location_name,
                  links.isp_id, isps.name AS isp_name,
                  links.role_id, roles.label AS "role_name?",
                  links.connection_type_id, types.label AS "connection_type_name?",
                  links.circuit_id, links.download_mbps, links.upload_mbps,
                  links.stage, links.live_on, links.terminated_on,
                  links.details AS "details: Json<Details>", links.created_at,
                  count(*) OVER () AS "total!"
           FROM links
           JOIN locations ON locations.id = links.location_id
           JOIN projects ON projects.id = locations.project_id
           JOIN isps ON isps.id = links.isp_id
           LEFT JOIN list_options AS roles ON roles.id = links.role_id
           LEFT JOIN list_options AS types ON types.id = links.connection_type_id
           WHERE ($1::uuid IS NULL OR links.id = $1)
             AND ($2::text IS NULL OR strpos(
                  lower(concat_ws(' ', links.code, links.circuit_id, isps.name, locations.name,
                                  projects.name, links.details ->> 'static_ipv4')), lower($2)) > 0)
             AND ($3::uuid IS NULL OR locations.project_id = $3)
             AND ($4::uuid IS NULL OR links.location_id = $4)
             AND ($5::uuid IS NULL OR links.isp_id = $5)
             AND ($6::text IS NULL OR links.stage = $6)
             AND ($7::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_projects
                  WHERE user_id = $7 AND project_id = locations.project_id))
           ORDER BY lower(projects.name), lower(locations.name), locations.id,
                    roles.position NULLS LAST, links.code
           LIMIT $8 OFFSET $9"#,
        id,
        filter.search,
        filter.project_id,
        filter.location_id,
        filter.isp_id,
        filter.stage.map(Stage::as_str),
        filter.visible_to,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await
}

/// Whether another link at the location has this role and is not over.
pub async fn is_role_taken(
    conn: &mut PgConnection,
    location_id: Uuid,
    role_id: Uuid,
    except_link_id: Option<Uuid>,
) -> sqlx::Result<bool> {
    let ends: Vec<String> = Stage::ALL
        .into_iter()
        .filter(|stage| stage.is_end())
        .map(|stage| stage.as_str().to_owned())
        .collect();
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM links
               WHERE location_id = $1 AND role_id = $2 AND id IS DISTINCT FROM $3
                 AND stage <> ALL($4)) AS "is_taken!""#,
        location_id,
        role_id,
        except_link_id,
        &ends
    )
    .fetch_one(conn)
    .await
}

/// Stores a new link.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    location_id: Uuid,
    stage: Stage,
    live_on: Option<NaiveDate>,
    input: &LinkInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO links
             (id, location_id, stage, live_on, isp_id, role_id, connection_type_id, circuit_id,
              download_mbps, upload_mbps, details)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        id,
        location_id,
        stage.as_str(),
        live_on,
        input.isp_id,
        input.role_id,
        input.connection_type_id,
        input.circuit_id,
        input.download_mbps,
        input.upload_mbps,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores changed details. The stage has its own function.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &LinkInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE links
         SET isp_id = $2, role_id = $3, connection_type_id = $4, circuit_id = $5,
             download_mbps = $6, upload_mbps = $7, details = $8, updated_at = now()
         WHERE id = $1",
        id,
        input.isp_id,
        input.role_id,
        input.connection_type_id,
        input.circuit_id,
        input.download_mbps,
        input.upload_mbps,
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Moves a link to a stage and stores the days that belong to it.
pub async fn set_stage(
    conn: &mut PgConnection,
    id: Uuid,
    stage: Stage,
    live_on: Option<NaiveDate>,
    terminated_on: Option<NaiveDate>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE links SET stage = $2, live_on = $3, terminated_on = $4, updated_at = now()
         WHERE id = $1",
        id,
        stage.as_str(),
        live_on,
        terminated_on
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a link and everything that belongs to it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM links WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
