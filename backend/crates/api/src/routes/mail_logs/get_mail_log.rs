//! `GET /api/mail-logs/{id}`

use axum::{Json, extract::State};
use domain::mail_logs::MailLog;
use services::mail_logs;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Shows one email that was sent or read.
#[utoipa::path(
    get,
    path = "/mail-logs/{id}",
    tag = "mail_logs",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = MailLog), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_mail_log(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<MailLog>> {
    Ok(Json(mail_logs::get_mail_log(&state.ctx, &actor, id).await?))
}
