//! `PUT /api/email-reports/{id}`

use axum::{Json, extract::State};
use domain::email_reports::{EmailReport, EmailReportInput};
use services::email_reports;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a report that goes out by email.
#[utoipa::path(
    put,
    path = "/email-reports/{id}",
    tag = "email_reports",
    params(("id" = Uuid, Path)),
    request_body = EmailReportInput,
    responses((status = 200, body = EmailReport), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_email_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<EmailReportInput>,
) -> ApiResult<Json<EmailReport>> {
    Ok(Json(
        email_reports::update_email_report(&state.ctx, &actor, id, body).await?,
    ))
}
