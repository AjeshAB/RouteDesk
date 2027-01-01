//! `POST /api/contacts`

use axum::{Json, extract::State, http::StatusCode};
use domain::{
    contacts::{Contact, ContactInput},
    shared::RecordOwner,
};
use serde::Deserialize;
use services::contacts;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// A new contact and the record it belongs to.
#[derive(Deserialize, ToSchema)]
pub struct NewContactRequest {
    /// The record.
    owner: RecordOwner,
    /// The person.
    contact: ContactInput,
}

/// Adds a contact to a project, location, ISP or link.
#[utoipa::path(
    post,
    path = "/contacts",
    tag = "contacts",
    request_body = NewContactRequest,
    responses((status = 201, body = Contact), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_contact(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewContactRequest>,
) -> ApiResult<(StatusCode, Json<Contact>)> {
    let created = contacts::create_contact(&state.ctx, &actor, body.owner, body.contact).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
