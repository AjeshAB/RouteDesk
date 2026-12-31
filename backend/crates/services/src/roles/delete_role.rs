//! Removing a role.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_editable_role;
use crate::{AppContext, ServiceResult, shared::explain_constraint};

/// Removes a role that nobody holds. It also disappears from role sets.
pub async fn delete_role(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(roles::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let role = load_editable_role(&mut tx, actor, id).await?;

    // The database refuses to remove a role that is in use, even if it was
    // given to someone a moment ago.
    db::roles::delete(&mut tx, id).await.map_err(|error| {
        explain_constraint(
            error,
            "user_roles_role_id_fkey",
            DomainError::Conflict(
                "Users still have this role. Give them another role first.".to_owned(),
            ),
        )
    })?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            entity_type: EntityType::Role,
            entity_id: id,
            action: ChangeAction::Deleted,
            changes: Changes::default().compare("name", &Some(role.name), &None),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
