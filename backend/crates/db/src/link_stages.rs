//! The `link_stage_events` table: every step a link took.

use chrono::NaiveDate;
use domain::links::{Stage, StageEvent};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A step to record.
pub struct NewStageEvent<'a> {
    /// The link.
    pub link_id: Uuid,
    /// Stage before. Empty for the first event.
    pub from: Option<Stage>,
    /// Stage after.
    pub to: Stage,
    /// Why, or anything worth remembering.
    pub note: Option<&'a str>,
    /// The day it happened.
    pub happened_on: NaiveDate,
    /// Who entered it.
    pub actor_id: Uuid,
}

/// Lists the steps of a link, newest first.
pub async fn list(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<Vec<StageEvent>> {
    sqlx::query!(
        r#"SELECT from_stage, to_stage, note, happened_on, link_stage_events.created_at,
                  users.full_name AS "actor_name?"
           FROM link_stage_events
           LEFT JOIN users ON users.id = link_stage_events.actor_id
           WHERE link_id = $1
           ORDER BY link_stage_events.id DESC"#,
        link_id
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(StageEvent {
            from_stage: row.from_stage.as_deref().map(parse_stored).transpose()?,
            to_stage: parse_stored(&row.to_stage)?,
            note: row.note,
            happened_on: row.happened_on,
            actor_name: row.actor_name,
            created_at: row.created_at,
        })
    })
    .collect()
}

/// Records a step. Call it in the same transaction as the move.
pub async fn insert(conn: &mut PgConnection, event: NewStageEvent<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO link_stage_events
             (link_id, from_stage, to_stage, note, happened_on, actor_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
        event.link_id,
        event.from.map(Stage::as_str),
        event.to.as_str(),
        event.note,
        event.happened_on,
        event.actor_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
