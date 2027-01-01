//! Rules for writing in a timeline.

use domain::{shared::DomainError, tickets::TicketEntryInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Cleans and checks an entry. A kind that is switched off is fine only if the
/// entry had it before.
pub(super) async fn check_entry(
    conn: &mut PgConnection,
    input: TicketEntryInput,
    type_before: Option<Uuid>,
) -> ServiceResult<TicketEntryInput> {
    let entry_type = match input.type_id {
        Some(id) => {
            let types = db::ticket_entry_types::list(conn).await?;
            let found = types
                .into_iter()
                .find(|item| item.id == id && (item.input.is_active || type_before == Some(id)))
                .ok_or_else(|| DomainError::field("type_id", "Choose one of the options."))?;
            Some(found)
        }
        None => None,
    };
    Ok(input.checked(entry_type.as_ref())?)
}

/// Checks that everyone whom an entry mentions can see tickets. A reply mentions
/// nobody: the customer would read the names of colleagues.
pub(super) async fn require_mentionable(
    conn: &mut PgConnection,
    input: &TicketEntryInput,
) -> ServiceResult<()> {
    if input.mentioned_ids.is_empty() {
        return Ok(());
    }
    if input.is_public {
        return Err(DomainError::field(
            "body",
            "Mention colleagues in an internal note. The customer reads this reply.",
        )
        .into());
    }
    let candidates = db::ticket_assignees::list_candidates(conn, None).await?;
    let is_known = |id: &Uuid| candidates.iter().any(|person| person.id == *id);
    if !input.mentioned_ids.iter().all(is_known) {
        return Err(
            DomainError::field("body", "Mention only colleagues who can see tickets.").into(),
        );
    }
    Ok(())
}
