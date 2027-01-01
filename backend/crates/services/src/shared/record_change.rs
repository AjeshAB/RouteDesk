//! Writing to the change log.

use domain::change_log::{ChangeAction, ChangeEntry, Changes, EntityType};
use sqlx::PgConnection;
use uuid::Uuid;

use super::Author;
use crate::ServiceResult;

/// Records what somebody did to a record. An update that changed nothing leaves no
/// trace.
pub(crate) async fn record_change<'a>(
    conn: &mut PgConnection,
    author: impl Into<Author<'a>>,
    (entity_type, entity_id): (EntityType, Uuid),
    action: ChangeAction,
    changes: Changes,
) -> ServiceResult<()> {
    if matches!(action, ChangeAction::Updated) && changes.is_empty() {
        return Ok(());
    }
    let author = author.into();
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id: author.actor.map(|actor| actor.user_id),
            rule_name: author.rule_name.map(str::to_owned),
            entity_type,
            entity_id,
            action,
            changes,
        },
    )
    .await?;
    Ok(())
}
