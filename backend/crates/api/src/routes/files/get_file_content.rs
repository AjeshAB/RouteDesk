//! `GET /api/files/{id}/content`

use axum::{
    extract::State,
    response::{IntoResponse, Response},
};
use services::files;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    file_headers::file_headers,
    state::AppState,
};

/// Opens a file. Pictures and PDF files are shown, others are downloaded.
#[utoipa::path(
    get,
    path = "/files/{id}/content",
    tag = "files",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, content_type = "application/octet-stream", body = Vec<u8>),
        (status = "4XX", body = ErrorBody),
    ),
)]
pub async fn get_file_content(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Response> {
    let found = files::get_file_content(&state.ctx, &actor, id).await?;
    let format = found.file.format;
    let headers = file_headers(
        &found.file.name,
        format.content_type(),
        format.is_shown_in_browser(),
    );
    Ok((headers, found.content).into_response())
}
