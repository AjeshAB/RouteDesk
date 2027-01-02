//! Saying whether a role needs two-step sign-in.

use domain::{
    access::{Actor, catalogue::roles},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::Role,
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Makes everybody with the role sign in with a code from an app, or stops
/// insisting on it.
///
/// People with the role who have not set it up are asked to from their next
/// request. This works for the Admin role too, which is otherwise fixed, but
/// only an Admin may change it there.
pub async fn require_two_factor(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    is_required: bool,
) -> ServiceResult<Role> {
    actor.require(roles::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = db::roles::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The role"))?;
    if before.is_protected {
        actor.require_admin()?;
    } else {
        actor.require_can_grant(&before.permissions)?;
    }

    if before.requires_two_factor != is_required {
        db::roles::set_requires_two_factor(&mut tx, id, is_required).await?;
        db::change_log::insert(
            &mut tx,
            ChangeEntry {
                actor_id: Some(actor.user_id),
                rule_name: None,
                entity_type: EntityType::Role,
                entity_id: id,
                action: ChangeAction::Updated,
                changes: Changes::default().compare(
                    "requires_two_factor",
                    &before.requires_two_factor,
                    &is_required,
                ),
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
