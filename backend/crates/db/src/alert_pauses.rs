//! The `alert_pauses` table: times in which nobody is told.

use domain::alerts::{AlertOwner, AlertOwnerKind, AlertPause, AlertPauseInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::alert_owner::owner_of;

/// Lists the pauses that have not ended, the one that ends first on top.
pub async fn list_running(conn: &mut PgConnection) -> sqlx::Result<Vec<AlertPause>> {
    let rows = sqlx::query!(
        r#"SELECT alert_pauses.id, project_id, location_id, link_id, ends_at, reason,
                  users.full_name AS "actor_name?"
           FROM alert_pauses LEFT JOIN users ON users.id = alert_pauses.actor_id
           WHERE ends_at > now() ORDER BY ends_at, alert_pauses.id"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| AlertPause {
            id: row.id,
            owner: owner_of(row.project_id, row.location_id, row.link_id),
            ends_at: row.ends_at,
            reason: row.reason,
            actor_name: row.actor_name,
        })
        .collect())
}

/// Starts a pause.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    owner: AlertOwner,
    input: &AlertPauseInput,
    actor_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO alert_pauses (id, project_id, location_id, link_id, ends_at, reason, actor_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        owner.id_if(AlertOwnerKind::Project),
        owner.id_if(AlertOwnerKind::Location),
        owner.id_if(AlertOwnerKind::Link),
        input.ends_at,
        input.reason,
        actor_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends a pause now.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM alert_pauses WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
