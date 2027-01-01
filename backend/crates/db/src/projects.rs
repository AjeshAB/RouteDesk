//! The `projects` table.

use chrono::{DateTime, Utc};
use domain::{
    fields::Details,
    projects::{Project, ProjectFilter, ProjectInput},
    shared::PageRequest,
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `projects` row with its counts.
struct ProjectRow {
    id: Uuid,
    code: String,
    name: String,
    status: String,
    details: Json<Details>,
    created_at: DateTime<Utc>,
    location_count: i64,
    link_count: i64,
    total: i64,
}

impl TryFrom<ProjectRow> for Project {
    type Error = sqlx::Error;

    fn try_from(row: ProjectRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            status: parse_stored(&row.status)?,
            details: row.details.0,
            location_count: row.location_count,
            link_count: row.link_count,
            created_at: row.created_at,
        })
    }
}

/// Lists projects by name, and counts how many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &ProjectFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Project>, i64)> {
    let rows = select(conn, None, filter, page).await?;
    let total = rows.first().map_or(0, |row| row.total);
    let projects = rows
        .into_iter()
        .map(Project::try_from)
        .collect::<Result<_, _>>()?;
    Ok((projects, total))
}

/// Loads one project, if the given customer login can see it.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
    visible_to: Option<Uuid>,
) -> sqlx::Result<Option<Project>> {
    let filter = ProjectFilter {
        visible_to,
        ..ProjectFilter::default()
    };
    select(conn, Some(id), &filter, PageRequest::new(None, None))
        .await?
        .pop()
        .map(Project::try_from)
        .transpose()
}

/// Loads projects that match, by name.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    filter: &ProjectFilter,
    page: PageRequest,
) -> sqlx::Result<Vec<ProjectRow>> {
    sqlx::query_as!(
        ProjectRow,
        r#"SELECT id, code, name, status, details AS "details: Json<Details>", created_at,
                  (SELECT count(*) FROM locations WHERE project_id = projects.id)
                      AS "location_count!",
                  (SELECT count(*) FROM links
                   JOIN locations ON locations.id = links.location_id
                   WHERE locations.project_id = projects.id) AS "link_count!",
                  count(*) OVER () AS "total!"
           FROM projects
           WHERE ($1::uuid IS NULL OR id = $1)
             AND ($2::text IS NULL
                  OR strpos(lower(name), lower($2)) > 0
                  OR strpos(lower(code), lower($2)) > 0)
             AND ($3::text IS NULL OR status = $3)
             AND ($4::uuid IS NULL OR EXISTS (
                  SELECT 1 FROM user_projects WHERE user_id = $4 AND project_id = projects.id))
           ORDER BY lower(name), id
           LIMIT $5 OFFSET $6"#,
        id,
        filter.search,
        filter.status.map(|status| status.as_str()),
        filter.visible_to,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await
}

/// Stores a new project.
pub async fn insert(conn: &mut PgConnection, id: Uuid, input: &ProjectInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO projects (id, name, status, details) VALUES ($1, $2, $3, $4)",
        id,
        input.name,
        input.status.as_str(),
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed project.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &ProjectInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE projects SET name = $2, status = $3, details = $4, updated_at = now()
         WHERE id = $1",
        id,
        input.name,
        input.status.as_str(),
        Json(&input.details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a project with its contacts and billing profiles. Fails if it still
/// has locations.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM projects WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Finds a project by its name, ignoring case, as the unique index does.
pub async fn find_id_by_name(conn: &mut PgConnection, name: &str) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM projects WHERE lower(name) = lower($1)",
        name
    )
    .fetch_optional(conn)
    .await
}
