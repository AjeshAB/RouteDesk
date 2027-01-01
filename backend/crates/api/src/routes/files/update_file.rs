//! `PUT /api/files/{id}`

use axum::{Json, extract::State};
use domain::files::{FileInput, StoredFile};
use services::files;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes the name, type, audience or note of a file.
#[utoipa::path(
    put,
    path = "/files/{id}",
    tag = "files",
    params(("id" = Uuid, Path)),
    request_body = FileInput,
    responses((status = 200, body = StoredFile), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_file(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<FileInput>,
) -> ApiResult<Json<StoredFile>> {
    Ok(Json(
        files::update_file(&state.ctx, &actor, id, body).await?,
    ))
}
