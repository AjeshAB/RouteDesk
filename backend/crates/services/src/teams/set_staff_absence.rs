//! Noting that a person is away or back.

use chrono::Utc;
use domain::{
    access::{Actor, Portal},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    teams::StaffAbsence,
};
use uuid::Uuid;

use super::shared::require_absence_access;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Notes that a member of staff is away or back. Teams that leave out people who
/// are away give them no new tickets meanwhile. Those they have stay with them.
pub async fn set_staff_absence(
    ctx: &AppContext,
    actor: &Actor,
    user_id: Uuid,
    absence: StaffAbsence,
) -> ServiceResult<StaffAbsence> {
    require_absence_access(actor, user_id)?;
    let absence = absence.checked(Utc::now())?;
    let mut tx = ctx.pool.begin().await?;
    db::users::find(&mut tx, user_id)
        .await?
        .filter(|user| {
            let is_staff = |portal| portal == Portal::Operations;
            user.roles.iter().all(|role| is_staff(role.portal))
        })
        .ok_or(DomainError::NotFound("The user"))?;
    let before = db::staff_absences::find(&mut tx, user_id).await?;
    db::staff_absences::set(&mut tx, user_id, absence).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::User, user_id),
        ChangeAction::Updated,
        Changes::default()
            .compare("is_away", &before.is_away, &absence.is_away)
            .compare("back_on", &before.back_at, &absence.back_at),
    )
    .await?;
    tx.commit().await?;
    Ok(absence)
}
