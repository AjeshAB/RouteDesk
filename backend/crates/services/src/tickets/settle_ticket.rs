//! What follows from every change to a ticket.

use domain::{
    shared::DomainError,
    ticket_rules::{RuleTrigger, changed_fields},
    tickets::Ticket,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    run_rules::run_rules, share_ticket::share_ticket, shared::record_ticket_change, tell_staff,
    ticket_clock::refresh_clock,
};
use crate::{ServiceResult, shared::Author, ticket_emails::email_customer};

/// Ends every change to a ticket, in the same transaction: records it, brings the
/// clock in line, lets the rules act, finds somebody for a ticket that nobody has,
/// and tells the people concerned. Returns the ticket as it is in the end.
///
/// `before` is the ticket before the change, or nothing if it is new.
pub(crate) async fn settle_ticket(
    conn: &mut PgConnection,
    author: impl Into<Author<'_>>,
    trigger: RuleTrigger,
    before: Option<&Ticket>,
    id: Uuid,
) -> ServiceResult<Ticket> {
    let author = author.into();
    let changed = find(conn, id).await?;
    record_ticket_change(conn, author, before, Some(&changed)).await?;
    if author.is_person() {
        db::tickets::note_activity(conn, id).await?;
    }
    refresh_clock(conn, id).await?;
    tell_staff::about_change(conn, author, before, &changed).await?;
    email_customer::about_change(conn, before, &changed).await?;

    let fields = before.map_or_else(Vec::new, |before| changed_fields(before, &changed));
    let has_acted = run_rules(conn, id, |rule| {
        rule.starts_with(trigger, &fields)
            // A reply that opens a ticket again changes it as well.
            || !fields.is_empty() && rule.starts_with(RuleTrigger::Changed, &fields)
    })
    .await?;
    if has_acted {
        refresh_clock(conn, id).await?;
    }

    let is_new_to_team = |ticket: &Ticket| {
        before.is_none_or(|before| {
            before.team_id != ticket.team_id || before.resolved_at != ticket.resolved_at
        })
    };
    let ticket = find(conn, id).await?;
    if is_new_to_team(&ticket) {
        share_ticket(conn, &ticket).await?;
    }
    find(conn, id).await
}

/// Loads a ticket whose permission was checked already.
pub(super) async fn find(conn: &mut PgConnection, id: Uuid) -> ServiceResult<Ticket> {
    let found = db::tickets::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The ticket"))?)
}
