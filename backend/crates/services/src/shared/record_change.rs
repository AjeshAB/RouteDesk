//! Writing to the change log.

use domain::{
    access::Actor,
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Records what a person did to a record, or `None` for RouteDesk itself. An update that changed nothing leaves
/// no trace.
pub(crate) async fn record_change<'a>(
    conn: &mut PgConnection,
    actor: impl Into<Option<&'a Actor>>,
    (entity_type, entity_id): (EntityType, Uuid),
    action: ChangeAction,
    changes: Changes,
) -> ServiceResult<()> {
    if matches!(action, ChangeAction::Updated) && changes.is_empty() {
        return Ok(());
    }
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id: actor.into().map(|actor| actor.user_id),
            entity_type,
            entity_id,
            action,
            changes,
        },
    )
    .await?;
    Ok(())
}
