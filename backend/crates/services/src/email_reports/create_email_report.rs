//! Adding a report.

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

/// Adds a report. It goes out for the first time when its next time comes.
pub async fn create_email_report(
    ctx: &AppContext,
    actor: &Actor,
    input: EmailReportInput,
) -> ServiceResult<EmailReport> {
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, actor, input).await?;
    let now = company_day(&mut tx).await?.now;
    let id = Uuid::now_v7();
    db::email_reports::insert(&mut tx, id, &input, now)
        .await
        .map_err(explain_taken)?;
    let created = load_report(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::EmailReport, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created.input)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
