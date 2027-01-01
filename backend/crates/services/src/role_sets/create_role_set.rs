//! Adding a role set.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::{RoleSet, RoleSetInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_role_set, require_roles_fit};
use crate::{AppContext, ServiceResult};

/// Adds a role set.
///
/// A set grants nothing by itself. Whoever applies it to a user must be allowed
/// to give each of its roles, which is checked at that point.
pub async fn create_role_set(
    ctx: &AppContext,
    actor: &Actor,
    input: &RoleSetInput,
) -> ServiceResult<RoleSet> {
    actor.require(roles::CREATE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    require_roles_fit(&mut tx, input).await?;
    db::role_sets::insert(&mut tx, id, input)
        .await
        .map_err(explain_name_taken)?;
    let set = load_role_set(&mut tx, id).await?;
    let role_names: Vec<&str> = set.roles.iter().map(|role| role.name.as_str()).collect();
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::RoleSet,
            entity_id: id,
            action: ChangeAction::Created,
            changes: Changes::default()
                .initial("name", &set.name)
                .initial("description", &set.description)
                .initial("roles", &role_names),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(set)
}
