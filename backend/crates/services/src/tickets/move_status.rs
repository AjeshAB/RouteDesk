//! Moving a ticket to another status, whoever does it.

use domain::{
    shared::{DomainError, Validator},
    tickets::{StatusChange, Ticket, TicketEntryInput, TicketOptions, check_required_details},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{load_type_fields, type_of};
use crate::{ServiceResult, shared::Author};

/// Stores another status, together with the note and details that it insists on.
pub(super) async fn move_status(
    conn: &mut PgConnection,
    author: Author<'_>,
    options: &TicketOptions,
    before: &Ticket,
    change: StatusChange,
) -> ServiceResult<()> {
    let ticket_type = type_of(options, before.type_id)?;
    let status = options
        .statuses
        .iter()
        .find(|status| status.id == change.to_status_id)
        .ok_or(DomainError::NotFound("The status"))?;
    let change = change.checked(before.status_id, status, ticket_type)?;

    let fields = load_type_fields(conn, ticket_type).await?;
    let mut validator = Validator::default();
    let details = before
        .details
        .clone()
        .merged(change.details)
        .checked(&fields, &mut validator)?;
    validator.finish()?;
    check_required_details(status, &fields, &details)?;

    db::tickets::set_status(conn, before.id, status.id, &details).await?;
    if let Some(note) = change.note {
        let entry = TicketEntryInput::note(note);
        let author = author.of_entry();
        db::ticket_entries::insert(conn, Uuid::now_v7(), before.id, author, &entry).await?;
    }
    Ok(())
}
