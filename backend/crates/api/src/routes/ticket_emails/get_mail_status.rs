//! `GET /api/mail-status`

use axum::{Json, extract::State};
use domain::ticket_emails::MailStatus;
use services::ticket_emails;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Says whether emails go out and come in.
#[utoipa::path(
    get,
    path = "/mail-status",
    tag = "ticket_emails",
    responses((status = 200, body = MailStatus), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_mail_status(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<MailStatus>> {
    Ok(Json(
        ticket_emails::get_mail_status(&state.ctx, &actor).await?,
    ))
}
