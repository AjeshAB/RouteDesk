//! Taking care of an alert.

use domain::{access::Actor, shared::DomainError};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Notes that the person takes care of an alert, which stops its reminders for
/// everybody. Only people who were told about it can do this. The alert itself
/// keeps who it was and when.
pub async fn take_alert(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    if db::alerts::take(&mut conn, id, actor.user_id).await? {
        Ok(())
    } else {
        Err(DomainError::NotFound("The alert").into())
    }
}
