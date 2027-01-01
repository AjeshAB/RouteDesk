//! Listing the reports.

use chrono::NaiveDateTime;
use domain::{
    access::{Actor, catalogue::alerts},
    email_reports::{EmailReport, ReportKind, ReportKindInfo},
};

use crate::{AppContext, ServiceResult, shared::company_day};

/// A report and when it goes out next.
#[derive(Debug)]
pub struct ScheduledReport {
    /// The report.
    pub report: EmailReport,
    /// The next time, where our company is. Empty if it is off.
    pub next_at: Option<NaiveDateTime>,
}

/// Every report, and what a new one can be about.
#[derive(Debug)]
pub struct EmailReportList {
    /// The reports by name.
    pub reports: Vec<ScheduledReport>,
    /// What there is to choose from.
    pub kinds: Vec<ReportKindInfo>,
    /// Whether emails really go out. Otherwise they are only written to the log.
    pub has_mail_server: bool,
    /// Where our company is, whose time counts.
    pub time_zone: String,
}

/// Lists the reports with their schedule and recipients, but not what is in them.
pub async fn list_email_reports(ctx: &AppContext, actor: &Actor) -> ServiceResult<EmailReportList> {
    actor.require_staff()?;
    actor.require(alerts::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let here = company_day(&mut conn).await?;
    let reports = db::email_reports::list(&mut conn).await?;
    Ok(EmailReportList {
        reports: reports
            .into_iter()
            .map(|report| ScheduledReport {
                next_at: if report.input.is_on {
                    report.input.schedule.next_time(here.now)
                } else {
                    None
                },
                report,
            })
            .collect(),
        kinds: ReportKind::ALL
            .into_iter()
            .map(|kind| kind.info(actor.permissions.contains(kind.permission())))
            .collect(),
        has_mail_server: ctx.mailer.sender().is_some(),
        time_zone: here.time_zone,
    })
}
