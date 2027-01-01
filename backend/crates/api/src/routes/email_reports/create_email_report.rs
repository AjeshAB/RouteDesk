//! `POST /api/email-reports`

use axum::{Json, extract::State, http::StatusCode};
use domain::email_reports::{EmailReport, EmailReportInput};
use services::email_reports;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a report that goes out by email.
#[utoipa::path(
    post,
    path = "/email-reports",
    tag = "email_reports",
    request_body = EmailReportInput,
    responses((status = 201, body = EmailReport), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_email_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<EmailReportInput>,
) -> ApiResult<(StatusCode, Json<EmailReport>)> {
    let report = email_reports::create_email_report(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(report)))
}
