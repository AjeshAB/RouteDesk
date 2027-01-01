//! Adding a role.

use domain::{
    access::{Actor, Portal, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::{Role, RoleInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::explain_name_taken;
use crate::{AppContext, ServiceResult};

/// Adds a role with any mix of permissions that the actor holds themselves.
pub async fn create_role(
    ctx: &AppContext,
    actor: &Actor,
    portal: Portal,
    input: &RoleInput,
) -> ServiceResult<Role> {
    actor.require(roles::CREATE)?;
    actor.require_can_grant(&input.permissions)?;

    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::roles::insert(&mut tx, id, portal, input)
        .await
        .map_err(explain_name_taken)?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::Role,
            entity_id: id,
            action: ChangeAction::Created,
            changes: Changes::default()
                .initial("name", &input.name)
                .initial("description", &input.description)
                .initial("portal", &portal)
                .initial("permissions", &input.permissions.keys()),
        },
    )
    .await?;
    let role = db::roles::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The role"))?;
    tx.commit().await?;
    Ok(role)
}
