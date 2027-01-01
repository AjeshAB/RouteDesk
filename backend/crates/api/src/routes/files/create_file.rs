//! `POST /api/files`

use axum::{Json, extract::State, http::StatusCode};
use domain::files::{FileInput, StoredFile};
use services::files;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiFile, ApiQuery, CurrentUser, OwnerQuery},
    state::AppState,
};

/// Adds a file to a project, location, ISP or link. The body is the file, and the
/// address says the rest.
#[utoipa::path(
    post,
    path = "/files",
    tag = "files",
    params(OwnerQuery, FileInput),
    request_body(content = ApiFile, content_type = "application/octet-stream"),
    responses((status = 201, body = StoredFile), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_file(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(owner): ApiQuery<OwnerQuery>,
    ApiQuery(input): ApiQuery<FileInput>,
    ApiFile(content): ApiFile,
) -> ApiResult<(StatusCode, Json<StoredFile>)> {
    let created = files::create_file(&state.ctx, &actor, owner.into(), input, content).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
