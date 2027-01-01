//! Removing a role set.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_role_set;
use crate::{AppContext, ServiceResult};

/// Removes a role set. People who were given its roles keep them.
pub async fn delete_role_set(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(roles::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let set = load_role_set(&mut tx, id).await?;
    db::role_sets::delete(&mut tx, id).await?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::RoleSet,
            entity_id: id,
            action: ChangeAction::Deleted,
            changes: Changes::default().compare("name", &Some(set.name), &None),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
