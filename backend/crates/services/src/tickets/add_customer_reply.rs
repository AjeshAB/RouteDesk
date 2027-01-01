//! Writing down what a customer answered, on screen or by email.

use domain::{
    ticket_emails::add_address,
    ticket_rules::RuleTrigger,
    tickets::{StatusGroup, Ticket, TicketEntryInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{settle_ticket::settle_ticket, shared::type_of};
use crate::{ServiceResult, shared::Author, ticket_settings::load_options};

/// Adds a message of a customer to a locked ticket, and opens the ticket again if
/// it was done. Whoever writes gets the answers by email from now on. The caller
/// checks whether they may write here.
pub(crate) async fn add_customer_reply(
    conn: &mut PgConnection,
    author: Author<'_>,
    address: &str,
    before: &Ticket,
    entry: &TicketEntryInput,
) -> ServiceResult<Ticket> {
    let id = before.id;
    if before.status_group == StatusGroup::Resolved {
        let options = load_options(conn).await?;
        let status_id = options.reopening_status(type_of(&options, before.type_id)?);
        db::tickets::set_status(conn, id, status_id, &before.details).await?;
    }
    if let Some(addresses) = add_address(&before.email_addresses, address) {
        db::tickets::set_email_addresses(conn, id, &addresses).await?;
    }
    db::ticket_entries::insert(conn, Uuid::now_v7(), id, author.of_entry(), entry).await?;
    db::tickets::set_awaits_reply(conn, id, true).await?;
    settle_ticket(conn, author, RuleTrigger::CustomerReplied, Some(before), id).await
}
