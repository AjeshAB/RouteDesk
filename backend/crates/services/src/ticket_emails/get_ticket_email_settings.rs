//! Reading what customers are emailed about.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_emails::TicketEmailSettings,
};

use crate::{AppContext, ServiceResult};

/// Loads the settings for emails about tickets.
pub async fn get_ticket_email_settings(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<TicketEmailSettings> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::ticket_email_settings::load(&mut conn).await?)
}
