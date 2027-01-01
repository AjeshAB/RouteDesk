//! Messages to certain people about a ticket.
//!
//! They are only written down here, like every alert. The timer shows them and
//! sends them out, by the alert rules that an administrator set.

use domain::{alerts::AlertEvent, tickets::Ticket};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceResult, shared::Author};

/// Tells the people whom a change concerns.
pub(super) async fn about_change(
    conn: &mut PgConnection,
    author: Author<'_>,
    before: Option<&Ticket>,
    after: &Ticket,
) -> ServiceResult<()> {
    about_assignment(conn, author, before, after).await?;
    about_status(conn, author, before, after).await
}

/// Tells people that they have a ticket from now on. Who takes one is not told.
async fn about_assignment(
    conn: &mut PgConnection,
    author: Author<'_>,
    before: Option<&Ticket>,
    after: &Ticket,
) -> ServiceResult<()> {
    let had_it =
        |id| before.is_some_and(|before| before.assignees.iter().any(|person| person.id == id));
    let added = after.assignees.iter().map(|person| person.id);
    let user_ids = added.filter(|id| !had_it(*id)).collect();
    tell(
        conn,
        author,
        AlertEvent::TicketAssigned,
        after.id,
        user_ids,
        "",
    )
    .await
}

/// Tells the followers of a ticket about its new status.
async fn about_status(
    conn: &mut PgConnection,
    author: Author<'_>,
    before: Option<&Ticket>,
    after: &Ticket,
) -> ServiceResult<()> {
    if before.is_none_or(|before| before.status_id == after.status_id) {
        return Ok(());
    }
    let user_ids = after.followers.iter().map(|person| person.id).collect();
    tell(
        conn,
        author,
        AlertEvent::TicketStatus,
        after.id,
        user_ids,
        &after.status_name,
    )
    .await
}

/// Tells people something in somebody's own words.
pub(super) async fn in_words(
    conn: &mut PgConnection,
    author: Author<'_>,
    ticket_id: Uuid,
    user_ids: Vec<Uuid>,
    text: &str,
) -> ServiceResult<()> {
    let event = AlertEvent::TicketNotice;
    tell(conn, author, event, ticket_id, user_ids, text).await
}

/// Writes a message to people, without the one who caused it.
async fn tell(
    conn: &mut PgConnection,
    author: Author<'_>,
    event: AlertEvent,
    ticket_id: Uuid,
    mut user_ids: Vec<Uuid>,
    what: &str,
) -> ServiceResult<()> {
    user_ids.retain(|id| author.actor.is_none_or(|actor| actor.user_id != *id));
    user_ids.sort_unstable();
    user_ids.dedup();
    if user_ids.is_empty() {
        return Ok(());
    }
    let Some(mut alert) = db::ticket_alert_facts::find(conn, ticket_id).await? else {
        return Ok(());
    };
    alert.words.person = name_of(conn, author).await?;
    what.clone_into(&mut alert.words.what);
    let rules = db::alert_rules::list(conn).await?;
    let occasion = Uuid::now_v7().to_string();
    if let Some(alert) = alert.write(&rules, event, &occasion, "", user_ids) {
        db::alerts::open(conn, &alert).await?;
    }
    Ok(())
}

/// What an author is called in a message.
async fn name_of(conn: &mut PgConnection, author: Author<'_>) -> ServiceResult<String> {
    if let Some(name) = author.rule_name {
        return Ok(format!("Rule \"{name}\""));
    }
    if let (None, Some(sender)) = (author.actor, author.sender) {
        return Ok(sender.to_owned());
    }
    let user = match author.actor {
        Some(actor) => db::users::find(conn, actor.user_id).await?,
        None => None,
    };
    Ok(user.map_or_else(|| "RouteDesk".to_owned(), |user| user.full_name))
}
