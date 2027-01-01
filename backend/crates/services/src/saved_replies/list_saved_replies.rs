//! Listing saved replies.

use domain::{
    access::{Actor, catalogue::tickets},
    saved_replies::SavedReply,
};

use crate::{AppContext, ServiceResult};

/// Lists every saved reply with its placeholders, for staff who answer and for
/// those who write them.
pub async fn list_saved_replies(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<SavedReply>> {
    actor.require_staff()?;
    actor.require_any(&[tickets::EDIT, tickets::CONFIGURE])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::saved_replies::list(&mut conn).await?)
}
