//! Changing a report.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    email_reports::{EmailReport, EmailReportInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_taken, load_report};
use crate::{
    AppContext, ServiceResult,
    shared::{company_day, record_change},
};

/// Changes a report. Needs access to what was in it as well as to what will be:
/// otherwise somebody could take a report away that they may not even see.
pub async fn update_email_report(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: EmailReportInput,
) -> ServiceResult<EmailReport> {
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, actor, input).await?;
    let before = load_report(&mut tx, id).await?;
    actor.require(before.input.kind.permission())?;
    db::email_reports::update(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    if (before.input.is_on, &before.input.schedule) != (input.is_on, &input.schedule) {
        // A time of today that has passed already is not made up for.
        let now = company_day(&mut tx).await?.now;
        db::email_reports::set_handled_until(&mut tx, id, now).await?;
    }
    let after = load_report(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::EmailReport, id),
        ChangeAction::Updated,
        Changes::between(Some(&before.input), Some(&after.input)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
