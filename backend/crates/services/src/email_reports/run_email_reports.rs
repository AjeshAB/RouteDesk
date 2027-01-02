//! Writing the reports whose time has come.

use std::collections::BTreeSet;

use chrono::NaiveDateTime;
use db::email_report_emails::NewReportRun;
use domain::{alerts::AlertRecipients, email_reports::EmailReport};

use super::build_report::build_report;
use crate::{AppContext, ServiceResult, shared::company_day};

/// Days for which reports that were sent are kept. Long enough to find out why one
/// did not arrive.
const KEPT_DAYS: i32 = 30;

/// Writes every report whose time has come since it was last looked at. Runs on a
/// timer, so there is nobody whose permission could be checked: that happened when
/// the report was set up.
///
/// Safe to run as often as you like, also in several copies. Emails are only written
/// down here, and [`send_report_emails`](super::send_report_emails) sends them. After
/// a longer break each report goes out once, not once for every day that was missed.
pub async fn run_email_reports(ctx: &AppContext) -> ServiceResult<()> {
    let mut turn = ctx.pool.begin().await?;
    if !db::email_reports::try_lock(&mut turn).await? {
        return Ok(());
    }
    let now = company_day(&mut turn).await?.now;
    for report in db::email_reports::list(&mut turn).await? {
        let last_time = report.input.schedule.last_time(now);
        let Some(time) = last_time.filter(|time| *time > report.handled_until) else {
            continue;
        };
        if !report.input.is_on {
            continue;
        }
        // One that fails must not hold up the others. It is tried again next time.
        if let Err(error) = write_report(ctx, &report, time).await {
            tracing::error!(report_id = %report.id, %error, "a report could not be written");
        }
    }
    db::email_report_emails::delete_old(&mut turn, KEPT_DAYS).await?;
    turn.commit().await?;
    Ok(())
}

/// Writes one report and an email for each of its readers.
async fn write_report(
    ctx: &AppContext,
    report: &EmailReport,
    time: NaiveDateTime,
) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let built = build_report(ctx, &mut tx, &report.input, time.date()).await?;
    if !(built.is_empty && report.input.skips_empty) {
        let recipients = &report.input.recipients;
        let staff =
            db::alert_recipients::staff(&mut tx, &AlertRecipients::from(recipients), None, &[])
                .await?;
        // One email each, even for someone who is named twice.
        let addresses: BTreeSet<String> = staff
            .into_iter()
            .map(|person| person.email)
            .chain(recipients.emails.iter().cloned())
            .collect();
        let addresses: Vec<_> = addresses.into_iter().collect();
        if !addresses.is_empty() {
            let run = NewReportRun {
                report_id: report.id,
                subject: &built.written.subject,
                plain: &built.written.plain,
                html: &built.written.html,
            };
            let run_id = db::email_report_emails::insert(&mut tx, run, &addresses).await?;
            db::mail_logs::copy_report_emails(&mut tx, run_id).await?;
        }
    }
    db::email_reports::set_handled_until(&mut tx, report.id, time).await?;
    tx.commit().await?;
    Ok(())
}
