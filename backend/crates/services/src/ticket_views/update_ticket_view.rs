//! Changing a saved view.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    tickets::{TicketView, TicketViewInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_view, logged, require_another_shared_view};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes a view. Only its maker can take a shared view back, because it would
/// be gone for the person who does it otherwise.
pub async fn update_ticket_view(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketViewInput,
) -> ServiceResult<TicketView> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_view(&mut tx, actor, id).await?;
    before.require_changeable(actor)?;
    let input = check_input(&mut tx, actor, input).await?;
    if before.is_shared && !input.is_shared {
        if before.owner_id != Some(actor.user_id) {
            return Err(DomainError::Conflict(
                "Only the person who made this view can stop sharing it. You can save a copy \
                 for yourself."
                    .to_owned(),
            )
            .into());
        }
        require_another_shared_view(&mut tx).await?;
    }
    db::ticket_views::update(&mut tx, id, &input).await?;
    let after = load_view(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketView, id),
        ChangeAction::Updated,
        Changes::between(Some(&logged(&before)), Some(&logged(&after))),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
