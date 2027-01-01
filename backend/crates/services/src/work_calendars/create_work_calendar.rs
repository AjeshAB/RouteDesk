//! Adding a calendar.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    work_calendars::{WorkCalendar, WorkCalendarInput},
};
use uuid::Uuid;

use super::shared::{explain_taken, load_work_calendar};
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

/// Adds a calendar.
pub async fn create_work_calendar(
    ctx: &AppContext,
    actor: &Actor,
    input: WorkCalendarInput,
) -> ServiceResult<WorkCalendar> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked()?;
    db::work_calendars::insert(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let created = load_work_calendar(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    refresh_all_clocks(&mut tx).await?;
    tx.commit().await?;
    Ok(created)
}
