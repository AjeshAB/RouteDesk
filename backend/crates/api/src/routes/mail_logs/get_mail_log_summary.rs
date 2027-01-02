//! `GET /api/mail-logs/summary`

use axum::{Json, extract::State};
use domain::mail_logs::MailLogSummary;
use services::mail_logs;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Counts recent emails and lists the latest few, for the dashboard.
#[utoipa::path(
    get,
    path = "/mail-logs/summary",
    tag = "mail_logs",
    responses((status = 200, body = MailLogSummary), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_mail_log_summary(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<MailLogSummary>> {
    Ok(Json(
        mail_logs::summarise_mail_logs(&state.ctx, &actor).await?,
    ))
}
