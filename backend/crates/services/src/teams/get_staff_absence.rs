//! Looking up whether a person is away.

use domain::{access::Actor, teams::StaffAbsence};
use uuid::Uuid;

use super::shared::require_absence_access;
use crate::{AppContext, ServiceResult};

/// Tells whether a member of staff is away.
pub async fn get_staff_absence(
    ctx: &AppContext,
    actor: &Actor,
    user_id: Uuid,
) -> ServiceResult<StaffAbsence> {
    require_absence_access(actor, user_id)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::staff_absences::find(&mut conn, user_id).await?)
}
