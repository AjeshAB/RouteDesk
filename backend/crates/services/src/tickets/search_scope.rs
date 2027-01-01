//! What every search for tickets needs to know.

use chrono::Utc;
use domain::{
    access::Actor,
    fields::RecordKind,
    tickets::{TicketFields, TicketViewer},
};
use sqlx::PgConnection;

use crate::{ServiceResult, shared::load_fields};

/// Loads the fields of tickets as lists and filters use them.
pub(crate) async fn load_ticket_fields(conn: &mut PgConnection) -> ServiceResult<TicketFields> {
    let details = load_fields(conn, RecordKind::Ticket).await?;
    Ok(TicketFields::new(&details))
}

/// Loads what "me", "mine" and "today" mean for a person.
pub(crate) async fn load_viewer(
    conn: &mut PgConnection,
    actor: &Actor,
    utc_offset_minutes: i32,
) -> ServiceResult<TicketViewer> {
    Ok(TicketViewer {
        user_id: actor.user_id,
        team_ids: db::teams::ids_of_user(conn, actor.user_id).await?,
        utc_offset_minutes,
        now: Utc::now(),
    })
}
