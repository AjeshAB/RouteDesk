//! Removing a calendar.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_work_calendar;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraint, record_change},
};

/// Removes a calendar. Refused while a target uses it.
pub async fn delete_work_calendar(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_work_calendar(&mut tx, id).await?;
    db::work_calendars::delete(&mut tx, id)
        .await
        .map_err(|error| {
            explain_constraint(
                error,
                "ticket_targets_calendar_fkey",
                DomainError::Conflict(
                    "Time targets use this calendar. Choose another one for them first.".to_owned(),
                ),
            )
        })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
