//! `PUT /api/contacts/{id}`

use axum::{Json, extract::State};
use domain::contacts::{Contact, ContactInput};
use services::contacts;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a contact.
#[utoipa::path(
    put,
    path = "/contacts/{id}",
    tag = "contacts",
    params(("id" = Uuid, Path)),
    request_body = ContactInput,
    responses((status = 200, body = Contact), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_contact(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<ContactInput>,
) -> ApiResult<Json<Contact>> {
    Ok(Json(
        contacts::update_contact(&state.ctx, &actor, id, body).await?,
    ))
}
