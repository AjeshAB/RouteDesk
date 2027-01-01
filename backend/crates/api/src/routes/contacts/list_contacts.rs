//! `GET /api/contacts`

use axum::{Json, extract::State};
use domain::contacts::Contact;
use services::contacts;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser, OwnerQuery},
    state::AppState,
};

/// Lists the contacts of a project, location, ISP or link.
#[utoipa::path(
    get,
    path = "/contacts",
    tag = "contacts",
    params(OwnerQuery),
    responses((status = 200, body = Vec<Contact>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_contacts(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<OwnerQuery>,
) -> ApiResult<Json<Vec<Contact>>> {
    Ok(Json(
        contacts::list_contacts(&state.ctx, &actor, owner.into()).await?,
    ))
}
