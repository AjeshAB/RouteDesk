//! Seeing what became of emails that came in.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_emails::ReceivedEmail,
};

use crate::{AppContext, ServiceResult};

/// Enough to find out what happened to an email of today.
const MOST: i64 = 50;

/// Lists the latest emails, newest first.
pub async fn list_received_emails(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<ReceivedEmail>> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::received_emails::list_latest(&mut conn, MOST).await?)
}
