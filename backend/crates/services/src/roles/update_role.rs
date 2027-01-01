//! Changing a role.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::{Role, RoleInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_editable_role};
use crate::{AppContext, ServiceResult};

/// Changes a role's name, description and permissions.
///
/// Everyone who holds the role has the new permissions from their next request.
/// The portal is fixed, because changing it would move those people to another
/// portal. Copy the role instead.
pub async fn update_role(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    name: &str,
    description: &str,
    permission_keys: &[String],
) -> ServiceResult<Role> {
    actor.require(roles::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_editable_role(&mut tx, actor, id).await?;
    let input = RoleInput::new(name, description, permission_keys, before.portal)?;
    actor.require_can_grant(&input.permissions)?;

    db::roles::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;

    let changes = Changes::default()
        .compare("name", &before.name, &input.name)
        .compare("description", &before.description, &input.description)
        .compare(
            "permissions",
            &before.permissions.keys(),
            &input.permissions.keys(),
        );
    if !changes.is_empty() {
        db::change_log::insert(
            &mut tx,
            ChangeEntry {
                actor_id: Some(actor.user_id),
                rule_name: None,
                entity_type: EntityType::Role,
                entity_id: id,
                action: ChangeAction::Updated,
                changes,
            },
        )
        .await?;
    }
    let after = db::roles::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The role"))?;
    tx.commit().await?;
    Ok(after)
}
