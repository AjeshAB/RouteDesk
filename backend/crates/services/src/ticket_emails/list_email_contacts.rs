//! Finding people to email about a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_emails::EmailContact,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, tickets::load_ticket};

/// Lists the customer logins and contacts of the project that a ticket is about.
pub async fn list_email_contacts(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Vec<EmailContact>> {
    actor.require(tickets::EDIT)?;
    let mut conn = ctx.pool.acquire().await?;
    let Some(project_id) = load_ticket(&mut conn, actor, id).await?.project_id else {
        return Ok(Vec::new());
    };
    Ok(db::email_senders::list_of_project(&mut conn, project_id).await?)
}
