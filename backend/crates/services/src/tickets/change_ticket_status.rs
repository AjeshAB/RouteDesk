//! Moving a ticket to another status.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::{DomainError, Validator},
    tickets::{StatusChange, Ticket, TicketEntryInput, check_required_details},
};
use uuid::Uuid;

use super::shared::{
    load_ticket, load_ticket_to_change, load_type_fields, record_ticket_change, type_of,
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
    let ticket_type = type_of(&options, before.type_id)?;
    let status = options
        .statuses
        .iter()
        .find(|status| status.id == change.to_status_id)
        .ok_or(DomainError::NotFound("The status"))?;
    let change = change.checked(before.status_id, status, ticket_type)?;

    let fields = load_type_fields(&mut tx, ticket_type).await?;
    let mut validator = Validator::default();
    let details = before
        .details
        .clone()
        .merged(change.details)
        .checked(&fields, &mut validator)?;
    validator.finish()?;
    check_required_details(status, &fields, &details)?;

    db::tickets::set_status(&mut tx, id, status.id, &details).await?;
    if let Some(note) = change.note {
        let entry = TicketEntryInput::note(note);
        db::ticket_entries::insert(&mut tx, Uuid::now_v7(), id, actor.user_id, false, &entry)
            .await?;
    }
    let after = load_ticket(&mut tx, actor, id).await?;
    record_ticket_change(&mut tx, actor, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}
