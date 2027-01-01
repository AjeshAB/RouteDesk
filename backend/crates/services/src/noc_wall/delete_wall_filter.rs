//! Removing a saved filter of the NOC wall.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::{load_filter, logged, require_wall};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a filter. The wall itself does not change.
pub async fn delete_wall_filter(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    require_wall(actor)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_filter(&mut tx, actor, id).await?;
    before.require_changeable(actor)?;
    db::noc_wall_filters::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::NocWallFilter, id),
        ChangeAction::Deleted,
        Changes::between(Some(&logged(&before)), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
