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
