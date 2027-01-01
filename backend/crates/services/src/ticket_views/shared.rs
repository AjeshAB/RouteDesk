//! Helpers for the services of saved views.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{TicketView, TicketViewInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    tickets::{load_ticket_fields, load_viewer},
};

/// Loads a view that the person can open.
pub(super) async fn load_view(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<TicketView> {
    let found = db::ticket_views::find(conn, actor.user_id, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The view"))?)
}

/// Checks input, and that the person may share if they want to.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    actor: &Actor,
    input: TicketViewInput,
) -> ServiceResult<TicketViewInput> {
    if input.is_shared {
        actor.require(tickets::SHARE_VIEWS)?;
    }
    let fields = load_ticket_fields(conn).await?;
    let viewer = load_viewer(conn, actor, 0).await?;
    Ok(input.checked(&fields, &viewer)?)
}

/// What the change log keeps of a view.
pub(super) fn logged(view: &TicketView) -> TicketViewInput {
    TicketViewInput {
        name: view.name.clone(),
        is_shared: view.is_shared,
        settings: view.settings.clone(),
    }
}

/// Refuses to lose the last shared view, because the ticket page opens with it.
pub(super) async fn require_another_shared_view(conn: &mut PgConnection) -> ServiceResult<()> {
    if db::ticket_views::count_shared(conn).await? <= 1 {
        return Err(DomainError::Conflict(
            "This is the last shared view. Share another one first.".to_owned(),
        )
        .into());
    }
    Ok(())
}
