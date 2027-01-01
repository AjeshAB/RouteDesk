//! Listing who can be told.

use domain::{
    access::{Actor, catalogue::alerts},
    alerts::RecipientOptions,
};

use crate::{AppContext, ServiceResult};

/// Lists the names of staff and staff roles. Nothing else about them is shown, so
/// this does not need access to the list of users.
pub async fn list_recipient_options(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<RecipientOptions> {
    actor.require(alerts::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::alert_recipients::options(&mut conn).await?)
}
