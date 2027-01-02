//! `POST /api/contact-requests`

use axum::{extract::State, http::StatusCode};
use domain::contact_requests::ContactRequestInput;
use services::contact_requests;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::ApiJson,
    state::AppState,
};

/// Sends a message from the contact form of the public website. Needs no login.
/// The message becomes a ticket for the team that answers emails.
#[utoipa::path(
    post,
    path = "/contact-requests",
    tag = "contact_requests",
    request_body = ContactRequestInput,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn send_contact_request(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<ContactRequestInput>,
) -> ApiResult<StatusCode> {
    contact_requests::send_contact_request(&state.ctx, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
