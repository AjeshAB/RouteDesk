//! `POST /api/auth/logout`

use axum::{
    extract::State,
    http::{HeaderName, HeaderValue, StatusCode, header},
};
use services::auth;

use crate::{
    cookies::clear_session_cookie,
    error::{ApiResult, ErrorBody},
    extractors::CurrentSession,
    state::AppState,
};

/// Ends the session of this device and removes its cookie.
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "auth",
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn logout(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
) -> ApiResult<(StatusCode, [(HeaderName, HeaderValue); 1])> {
    auth::logout(&state.ctx, &current).await?;
    let cookie = clear_session_cookie(state.http.cookie_secure)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]))
}
