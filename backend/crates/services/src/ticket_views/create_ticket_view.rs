//! Saving a new view.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    tickets::{TicketView, TicketViewInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_view, logged};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Saves a view for the person, or for everyone.
pub async fn create_ticket_view(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketViewInput,
) -> ServiceResult<TicketView> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, actor, input).await?;
    db::ticket_views::insert(&mut tx, id, actor.user_id, &input).await?;
    let created = load_view(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketView, id),
        ChangeAction::Created,
        Changes::between(None, Some(&logged(&created))),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
