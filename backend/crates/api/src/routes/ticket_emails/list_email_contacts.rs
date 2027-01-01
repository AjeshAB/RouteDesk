//! `GET /api/tickets/{id}/email-contacts`

use axum::{Json, extract::State};
use domain::ticket_emails::EmailContact;
use services::ticket_emails;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists people who could be emailed about a ticket.
#[utoipa::path(
    get,
    path = "/tickets/{id}/email-contacts",
    tag = "ticket_emails",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = [EmailContact]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_email_contacts(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<EmailContact>>> {
    Ok(Json(
        ticket_emails::list_email_contacts(&state.ctx, &actor, id).await?,
    ))
}
