//! Changing a calendar.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    work_calendars::{WorkCalendar, WorkCalendarInput},
};
use uuid::Uuid;

use super::shared::{explain_taken, load_work_calendar};
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

/// Changes a calendar. Open tickets go by it at once.
pub async fn update_work_calendar(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: WorkCalendarInput,
) -> ServiceResult<WorkCalendar> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_work_calendar(&mut tx, id).await?;
    let input = input.checked()?;
    db::work_calendars::update(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let after = load_work_calendar(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    refresh_all_clocks(&mut tx).await?;
    tx.commit().await?;
    Ok(after)
}
