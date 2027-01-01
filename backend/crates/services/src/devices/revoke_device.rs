//! Logging out a device from a distance.

use domain::{
    access::{Actor, catalogue::devices},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, users::require_can_manage};

/// Ends any user's login. The device is logged out on its next request.
pub async fn revoke_device(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(devices::REVOKE)?;
    let mut tx = ctx.pool.begin().await?;
    let owner_id = db::sessions::find_owner(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The login"))?;
    // Ending one's own login needs no further rights.
    if owner_id != actor.user_id {
        let held = db::roles::list_for_user(&mut tx, owner_id).await?;
        require_can_manage(actor, &held)?;
    }

    db::sessions::revoke(&mut tx, id).await?;
    db::change_log::insert(
        &mut tx,
        ChangeEntry {
            actor_id: Some(actor.user_id),
            rule_name: None,
            entity_type: EntityType::Session,
            entity_id: id,
            action: ChangeAction::Revoked,
            changes: Changes::default(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
