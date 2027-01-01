//! `POST /api/email-reports/preview`

use axum::{Json, extract::State};
use domain::email_reports::EmailReportInput;
use serde::Serialize;
use services::email_reports;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// The email as it would be now.
#[derive(Serialize, ToSchema)]
pub struct ReportPreviewResponse {
    /// Its subject.
    subject: String,
    /// A whole HTML page. Show it apart from the rest of the site.
    html: String,
}

/// Shows a report, also one that is not saved yet, without sending it.
#[utoipa::path(
    post,
    path = "/email-reports/preview",
    tag = "email_reports",
    request_body = EmailReportInput,
    responses((status = 200, body = ReportPreviewResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn preview_email_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<EmailReportInput>,
) -> ApiResult<Json<ReportPreviewResponse>> {
    let written = email_reports::preview_email_report(&state.ctx, &actor, body).await?;
    Ok(Json(ReportPreviewResponse {
        subject: written.subject,
        html: written.html,
    }))
}
