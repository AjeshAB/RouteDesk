//! Listing the mail log.

use domain::{
    access::{Actor, catalogue::mail_logs},
    mail_logs::{MailLog, MailLogFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult, shared::company_day};

/// Lists the emails that were sent or read, newest first. Days count in the time
/// zone of our company.
pub async fn list_mail_logs(
    ctx: &AppContext,
    actor: &Actor,
    filter: MailLogFilter,
    page: PageRequest,
) -> ServiceResult<Page<MailLog>> {
    actor.require(mail_logs::VIEW)?;
    let filter = filter.checked()?;
    let mut conn = ctx.pool.acquire().await?;
    let time_zone = company_day(&mut conn).await?.time_zone;
    let total = db::mail_logs::count(&mut conn, &filter, &time_zone).await?;
    let items =
        db::mail_logs::list(&mut conn, &filter, &time_zone, page.limit(), page.offset()).await?;
    Ok(Page::new(items, total, page))
}
