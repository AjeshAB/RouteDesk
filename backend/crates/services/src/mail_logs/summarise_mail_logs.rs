//! What the dashboard shows of the mail log.

use domain::{
    access::{Actor, catalogue::mail_logs},
    mail_logs::{MailLogFilter, MailLogSummary},
};

use crate::{AppContext, ServiceResult};

/// Enough to see at a glance whether mail works.
const LATEST: i64 = 5;

/// Counts recent emails and lists the latest few.
pub async fn summarise_mail_logs(ctx: &AppContext, actor: &Actor) -> ServiceResult<MailLogSummary> {
    actor.require(mail_logs::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let counts = db::mail_logs::count_recent(&mut conn).await?;
    // Without days the time zone does not matter.
    let latest =
        db::mail_logs::list(&mut conn, &MailLogFilter::default(), "UTC", LATEST, 0).await?;
    Ok(MailLogSummary {
        latest,
        failed: counts.failed,
        queued: counts.queued,
        sent_today: counts.sent_today,
        received_today: counts.received_today,
    })
}
