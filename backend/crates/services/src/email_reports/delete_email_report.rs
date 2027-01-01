//! Removing a report.

use domain::{
    access::{Actor, catalogue::alerts},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_report;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a report. Emails of it that still wait are not sent any more.
pub async fn delete_email_report(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require_staff()?;
    actor.require(alerts::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_report(&mut tx, id).await?;
    actor.require(before.input.kind.permission())?;
    db::email_reports::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::EmailReport, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before.input), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
