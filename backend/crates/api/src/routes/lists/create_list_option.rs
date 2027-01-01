//! `POST /api/list-options`

use axum::{Json, extract::State, http::StatusCode};
use domain::lists::{ListKey, ListOption, ListOptionInput};
use serde::Deserialize;
use services::lists;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// A new choice and the list it belongs to.
#[derive(Deserialize, ToSchema)]
pub struct NewListOptionRequest {
    /// The list.
    list: ListKey,
    /// The choice.
    option: ListOptionInput,
}

/// Adds a choice to a list.
#[utoipa::path(
    post,
    path = "/list-options",
    tag = "lists",
    request_body = NewListOptionRequest,
    responses((status = 201, body = ListOption), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_list_option(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewListOptionRequest>,
) -> ApiResult<(StatusCode, Json<ListOption>)> {
    let created = lists::create_list_option(&state.ctx, &actor, body.list, body.option).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
