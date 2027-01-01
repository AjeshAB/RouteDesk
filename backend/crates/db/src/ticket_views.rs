//! The `ticket_views` and `ticket_view_pins` tables.

use domain::tickets::{TicketView, TicketViewInput, TicketViewSettings};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Lists the views that a person can open: the shared ones in their order, then
/// the person's own by name.
pub async fn list(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<TicketView>> {
    select(conn, user_id, None).await
}

/// Loads a view if the person can open it.
pub async fn find(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<TicketView>> {
    Ok(select(conn, user_id, Some(id)).await?.pop())
}

/// Loads views that a person can open.
async fn select(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Option<Uuid>,
) -> sqlx::Result<Vec<TicketView>> {
    let rows = sqlx::query!(
        r#"SELECT ticket_views.id, name, owner_id, users.full_name AS "owner_name?", is_shared,
                  settings AS "settings: Json<TicketViewSettings>",
                  EXISTS (SELECT 1 FROM ticket_view_pins
                          WHERE view_id = ticket_views.id AND user_id = $1) AS "is_pinned!"
           FROM ticket_views
           LEFT JOIN users ON users.id = owner_id
           WHERE (is_shared OR owner_id = $1) AND ($2::uuid IS NULL OR ticket_views.id = $2)
           ORDER BY is_shared DESC, CASE WHEN is_shared THEN position END, lower(name),
                    ticket_views.id"#,
        user_id,
        id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TicketView {
            id: row.id,
            name: row.name,
            owner_id: row.owner_id,
            owner_name: row.owner_name,
            is_shared: row.is_shared,
            is_pinned: row.is_pinned,
            settings: row.settings.0,
        })
        .collect())
}

/// Counts the shared views.
pub async fn count_shared(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM ticket_views WHERE is_shared"#)
        .fetch_one(conn)
        .await
}

/// Stores a new view.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    owner_id: Uuid,
    input: &TicketViewInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_views (id, name, owner_id, is_shared, settings)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.name,
        owner_id,
        input.is_shared,
        Json(&input.settings) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed view.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketViewInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_views
         SET name = $2, is_shared = $3, settings = $4, updated_at = now() WHERE id = $1",
        id,
        input.name,
        input.is_shared,
        Json(&input.settings) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a view, also from every sidebar.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM ticket_views WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Puts a view in a person's sidebar or takes it out.
pub async fn set_pinned(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    is_pinned: bool,
) -> sqlx::Result<()> {
    if is_pinned {
        sqlx::query!(
            "INSERT INTO ticket_view_pins (view_id, user_id) VALUES ($1, $2)
             ON CONFLICT DO NOTHING",
            id,
            user_id
        )
        .execute(conn)
        .await?;
    } else {
        sqlx::query!(
            "DELETE FROM ticket_view_pins WHERE view_id = $1 AND user_id = $2",
            id,
            user_id
        )
        .execute(conn)
        .await?;
    }
    Ok(())
}
