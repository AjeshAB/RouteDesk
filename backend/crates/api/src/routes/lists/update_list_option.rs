//! `PUT /api/list-options/{id}`

use axum::{Json, extract::State};
use domain::lists::{ListOption, ListOptionInput};
use services::lists;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Renames, moves or switches off a choice.
#[utoipa::path(
    put,
    path = "/list-options/{id}",
    tag = "lists",
    params(("id" = Uuid, Path)),
    request_body = ListOptionInput,
    responses((status = 200, body = ListOption), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_list_option(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<ListOptionInput>,
) -> ApiResult<Json<ListOption>> {
    Ok(Json(
        lists::update_list_option(&state.ctx, &actor, id, body).await?,
    ))
}
