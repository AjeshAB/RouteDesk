//! Removing a saved view.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::{load_view, logged, require_another_shared_view};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a view. The tickets in it stay.
pub async fn delete_ticket_view(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_view(&mut tx, actor, id).await?;
    before.require_changeable(actor)?;
    if before.is_shared {
        require_another_shared_view(&mut tx).await?;
    }
    db::ticket_views::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketView, id),
        ChangeAction::Deleted,
        Changes::between(Some(&logged(&before)), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
