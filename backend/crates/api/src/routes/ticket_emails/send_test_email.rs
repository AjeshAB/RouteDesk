//! `POST /api/mail-status/test`

use axum::{Json, extract::State};
use serde::Serialize;
use services::ticket_emails;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Where the test went.
#[derive(Serialize, ToSchema)]
pub struct TestEmailSent {
    /// The address.
    pub address: String,
}

/// Emails the person who asks for it.
#[utoipa::path(
    post,
    path = "/mail-status/test",
    tag = "ticket_emails",
    responses((status = 200, body = TestEmailSent), (status = "4XX", body = ErrorBody)),
)]
pub async fn send_test_email(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<TestEmailSent>> {
    let address = ticket_emails::send_test_email(&state.ctx, &actor).await?;
    Ok(Json(TestEmailSent { address }))
}
