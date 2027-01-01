//! `POST /api/email-reports/send-to-me`

use axum::{Json, extract::State};
use domain::email_reports::EmailReportInput;
use services::email_reports;

use super::super::ticket_emails::TestEmailSent;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Emails a report, also one that is not saved yet, to the person who asks for it.
#[utoipa::path(
    post,
    path = "/email-reports/send-to-me",
    tag = "email_reports",
    request_body = EmailReportInput,
    responses((status = 200, body = TestEmailSent), (status = "4XX", body = ErrorBody)),
)]
pub async fn send_report_to_me(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<EmailReportInput>,
) -> ApiResult<Json<TestEmailSent>> {
    let address = email_reports::send_report_to_me(&state.ctx, &actor, body).await?;
    Ok(Json(TestEmailSent { address }))
}
