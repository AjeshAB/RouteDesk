//! `GET /api/email-reports`

use axum::{Json, extract::State};
use chrono::NaiveDateTime;
use domain::email_reports::{EmailReport, ReportKindInfo};
use serde::Serialize;
use services::email_reports;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// A report and when it goes out next.
#[derive(Serialize, ToSchema)]
pub struct ScheduledReportResponse {
    /// The report.
    #[serde(flatten)]
    report: EmailReport,
    /// The next time, where our company is. Empty if it is off.
    next_at: Option<NaiveDateTime>,
}

/// Every report, and what a new one can be about.
#[derive(Serialize, ToSchema)]
pub struct EmailReportListResponse {
    /// The reports by name.
    reports: Vec<ScheduledReportResponse>,
    /// What there is to choose from.
    kinds: Vec<ReportKindInfo>,
    /// Whether emails really go out. Otherwise they are only written to the log.
    has_mail_server: bool,
    /// Where our company is, whose time counts.
    time_zone: String,
}

/// Lists the reports that go out by email.
#[utoipa::path(
    get,
    path = "/email-reports",
    tag = "email_reports",
    responses((status = 200, body = EmailReportListResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_email_reports(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<EmailReportListResponse>> {
    let list = email_reports::list_email_reports(&state.ctx, &actor).await?;
    Ok(Json(EmailReportListResponse {
        reports: list
            .reports
            .into_iter()
            .map(|item| ScheduledReportResponse {
                report: item.report,
                next_at: item.next_at,
            })
            .collect(),
        kinds: list.kinds,
        has_mail_server: list.has_mail_server,
        time_zone: list.time_zone,
    }))
}
