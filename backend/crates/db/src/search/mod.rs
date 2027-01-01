//! Finding records of every kind by any of their facts.
//!
//! Each file has one query that says what can be found and by which facts.
//! Everything that the queries have in common, above all who may see what, is
//! written once in `found_query`, so a new kind cannot forget it.

mod billing_profiles;
mod charges;
mod contacts;
mod equipment;
mod expenses;
mod files;
mod found_query;
mod invoices;
mod isp_payments;
mod isps;
mod links;
mod locations;
mod logins;
mod projects;
mod roles;
mod scope;
mod teams;
mod ticket_entries;
mod tickets;
mod users;

use domain::search::{FoundRecord, SearchKind};
use sqlx::PgConnection;

pub use scope::SearchScope;

/// Finds the best matches of one kind, and counts all of them.
pub async fn find(
    conn: &mut PgConnection,
    kind: SearchKind,
    scope: &SearchScope,
) -> sqlx::Result<(Vec<FoundRecord>, i64)> {
    let rows = match kind {
        SearchKind::Project => projects::find(conn, scope).await,
        SearchKind::Location => locations::find(conn, scope).await,
        SearchKind::Link => links::find(conn, scope).await,
        SearchKind::Isp => isps::find(conn, scope).await,
        SearchKind::Ticket => tickets::find(conn, scope).await,
        SearchKind::Invoice => invoices::find(conn, scope).await,
        SearchKind::Contact => contacts::find(conn, scope).await,
        SearchKind::TicketEntry => ticket_entries::find(conn, scope).await,
        SearchKind::File => files::find(conn, scope).await,
        SearchKind::Equipment => equipment::find(conn, scope).await,
        SearchKind::Login => logins::find(conn, scope).await,
        SearchKind::BillingProfile => billing_profiles::find(conn, scope).await,
        SearchKind::Charge => charges::find(conn, scope).await,
        SearchKind::IspPayment => isp_payments::find(conn, scope).await,
        SearchKind::Expense => expenses::find(conn, scope).await,
        SearchKind::User => users::find(conn, scope).await,
        SearchKind::Team => teams::find(conn, scope).await,
        SearchKind::Role => roles::find(conn, scope).await,
    }?;
    let total = rows.first().map_or(0, |row| row.total);
    let found = rows
        .into_iter()
        .map(FoundRecord::try_from)
        .collect::<Result<_, _>>()?;
    Ok((found, total))
}
