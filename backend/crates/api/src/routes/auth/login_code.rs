//! `POST /api/auth/login/code`

use axum::{
    extract::State,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::AppendHeaders,
};
use domain::shared::DomainError;
use serde::Deserialize;
use services::auth;
use utoipa::ToSchema;

use crate::{
    cookies::{clear_challenge_cookie, read_challenge_token, session_cookie},
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, Client},
    state::AppState,
};

/// The second step of logging in.
#[derive(Deserialize, ToSchema)]
pub struct LoginCodeRequest {
    /// The six digits that the authenticator app shows, or a backup code.
    code: String,
}

/// Finishes a login with the code from the person's app, and sets the session
/// cookie.
///
/// Needs the cookie that `/auth/login` set. Answers `login_expired` when that
/// is missing or too old: the person then enters their password again.
#[utoipa::path(
    post,
    path = "/auth/login/code",
    tag = "auth",
    request_body = LoginCodeRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn login_code(
    State(state): State<AppState>,
    Client(client): Client,
    headers: HeaderMap,
    ApiJson(body): ApiJson<LoginCodeRequest>,
) -> ApiResult<(StatusCode, AppendHeaders<[(HeaderName, HeaderValue); 2]>)> {
    let token = read_challenge_token(&headers, state.http.cookie_secure)
        .ok_or(DomainError::LoginExpired)?;
    let session = auth::finish_login(&state.ctx, token, &body.code, &client).await?;
    let secure = state.http.cookie_secure;
    // Appended, because a plain list of headers would keep only the last one.
    Ok((
        StatusCode::NO_CONTENT,
        AppendHeaders([
            (
                header::SET_COOKIE,
                session_cookie(&session.token, session.expires_at, secure)?,
            ),
            (header::SET_COOKIE, clear_challenge_cookie(secure)?),
        ]),
    ))
}
