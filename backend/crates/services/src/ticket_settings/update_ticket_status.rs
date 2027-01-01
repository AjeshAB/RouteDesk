//! Changing a status.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    shared::DomainError,
    tickets::{TicketStatus, TicketStatusInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_options};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Changes a status or switches it off. What has it already keeps it, and
/// follows a new name.
pub async fn update_ticket_status(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketStatusInput,
) -> ServiceResult<TicketStatus> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let missing = DomainError::NotFound("The status");
    let before_all = load_options(&mut tx).await?;
    let before = before_all
        .statuses
        .iter()
        .find(|item| item.id == id)
        .ok_or(missing.clone())?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Ticket).await?)?;
    // What a resolved ticket is must not change behind its back.
    if input.group != before.input.group && db::tickets::has_status(&mut tx, id).await? {
        return Err(DomainError::field(
            "group",
            "Tickets have this status already. Add a new status for the other group instead.",
        )
        .into());
    }
    db::ticket_statuses::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_options(&mut tx).await?;
    after.check_usable()?;
    let after = after
        .statuses
        .into_iter()
        .find(|item| item.id == id)
        .ok_or(missing)?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
