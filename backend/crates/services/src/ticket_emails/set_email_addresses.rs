//! Choosing who is emailed about a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    ticket_emails::checked_addresses,
    ticket_rules::RuleTrigger,
    tickets::Ticket,
};
use uuid::Uuid;

use super::email_customer;
use crate::{
    AppContext, ServiceResult,
    tickets::{load_ticket_to_change, settle_ticket},
};

/// Replaces the addresses that emails about a ticket go to, and tells people who
/// are new. Answers that wait for somebody who was taken off are not sent.
pub async fn set_email_addresses(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    addresses: Vec<String>,
) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    let addresses = checked_addresses(&addresses)?;
    if let Some(own) = ctx.mailer.sender()
        && addresses.iter().any(|address| address == own)
    {
        return Err(DomainError::field(
            "addresses",
            format!("{own} is the address of the helpdesk itself."),
        )
        .into());
    }
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_to_change(&mut tx, actor, id).await?;
    let is_new = |address: &&String| !before.email_addresses.contains(address);
    let added: Vec<_> = addresses.iter().filter(is_new).cloned().collect();
    db::tickets::set_email_addresses(&mut tx, id, &addresses).await?;
    let dropped = db::ticket_emails::drop_waiting(&mut tx, id, &addresses).await?;
    let reason = "The address was taken off the ticket before the email went out.";
    db::mail_logs::cancel(&mut tx, &dropped, reason).await?;
    let after = settle_ticket(&mut tx, actor, RuleTrigger::Changed, Some(&before), id).await?;
    email_customer::about_being_added(&mut tx, &after, &added).await?;
    tx.commit().await?;
    Ok(after)
}
