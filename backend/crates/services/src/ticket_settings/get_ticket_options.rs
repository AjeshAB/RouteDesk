//! Loading everything that forms and filters of tickets offer.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::TicketOptions,
};

use super::shared::load_options;
use crate::{AppContext, ServiceResult};

/// Loads the statuses, types, priorities and other lists of tickets.
pub async fn get_ticket_options(ctx: &AppContext, actor: &Actor) -> ServiceResult<TicketOptions> {
    actor.require_staff()?;
    actor.require_any(&[tickets::VIEW, tickets::CREATE, tickets::CONFIGURE])?;
    load_options(&mut *ctx.pool.acquire().await?).await
}
