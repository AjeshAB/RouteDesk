//! Changing a role set.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::{RoleSet, RoleSetInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_role_set, require_roles_fit};
use crate::{AppContext, ServiceResult};

/// Changes a role set. People who were given its roles earlier keep them.
pub async fn update_role_set(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: &RoleSetInput,
) -> ServiceResult<RoleSet> {
    actor.require(roles::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_role_set(&mut tx, id).await?;
    require_roles_fit(&mut tx, input).await?;
    db::role_sets::update(&mut tx, id, input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_role_set(&mut tx, id).await?;

    let names =
        |set: &RoleSet| -> Vec<String> { set.roles.iter().map(|role| role.name.clone()).collect() };
    let changes = Changes::default()
        .compare("name", &before.name, &after.name)
        .compare("description", &before.description, &after.description)
        .compare("roles", &names(&before), &names(&after));
    if !changes.is_empty() {
        db::change_log::insert(
            &mut tx,
            ChangeEntry {
                actor_id: Some(actor.user_id),
                rule_name: None,
                entity_type: EntityType::RoleSet,
                entity_id: id,
                action: ChangeAction::Updated,
                changes,
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(after)
}
