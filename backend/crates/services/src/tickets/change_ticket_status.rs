//! Moving a ticket to another status.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_rules::RuleTrigger,
    tickets::{StatusChange, Ticket},
};
use uuid::Uuid;

use super::{
    move_status::move_status, settle_ticket::settle_ticket, shared::load_ticket_to_change,
};
use crate::{AppContext, ServiceResult, ticket_settings::load_options};

/// Changes the status, together with the note and details that it insists on.
pub async fn change_ticket_status(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    change: StatusChange,
) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let options = load_options(&mut tx).await?;
    move_status(&mut tx, actor.into(), &options, &before, change).await?;
    let after = settle_ticket(&mut tx, actor, RuleTrigger::Changed, Some(&before), id).await?;
    tx.commit().await?;
    Ok(after)
}
