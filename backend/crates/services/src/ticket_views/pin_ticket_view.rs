//! Keeping a view in the sidebar.

use domain::access::{Actor, catalogue::tickets};
use uuid::Uuid;

use super::shared::load_view;
use crate::{AppContext, ServiceResult};

/// Puts a view in the person's own sidebar or takes it out. This is a setting of
/// the screen and not a change to the view, so the change log leaves it out.
pub async fn pin_ticket_view(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    is_pinned: bool,
) -> ServiceResult<()> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_view(&mut conn, actor, id).await?;
    db::ticket_views::set_pinned(&mut conn, id, actor.user_id, is_pinned).await?;
    Ok(())
}
