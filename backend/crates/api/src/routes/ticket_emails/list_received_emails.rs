//! `GET /api/received-emails`

use axum::{Json, extract::State};
use domain::ticket_emails::ReceivedEmail;
use services::ticket_emails;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists the latest emails that came in.
#[utoipa::path(
    get,
    path = "/received-emails",
    tag = "ticket_emails",
    responses((status = 200, body = [ReceivedEmail]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_received_emails(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<ReceivedEmail>>> {
    Ok(Json(
        ticket_emails::list_received_emails(&state.ctx, &actor).await?,
    ))
}
