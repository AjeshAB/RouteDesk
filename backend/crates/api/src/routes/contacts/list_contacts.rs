//! `GET /api/contacts`

use axum::{Json, extract::State};
use domain::contacts::{Contact, ContactOwner, ContactOwnerKind};
use serde::Deserialize;
use services::contacts;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Names the record.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListContactsQuery {
    /// Kind of record.
    owner_kind: ContactOwnerKind,
    /// Its id.
    owner_id: Uuid,
}

/// Lists the contacts of a project, location, ISP or link.
#[utoipa::path(
    get,
    path = "/contacts",
    tag = "contacts",
    params(ListContactsQuery),
    responses((status = 200, body = Vec<Contact>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_contacts(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListContactsQuery>,
) -> ApiResult<Json<Vec<Contact>>> {
    let owner = ContactOwner {
        kind: query.owner_kind,
        id: query.owner_id,
    };
    Ok(Json(
        contacts::list_contacts(&state.ctx, &actor, owner).await?,
    ))
}
