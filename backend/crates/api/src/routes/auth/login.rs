//! `POST /api/auth/login`

use axum::{
    Json,
    extract::State,
    http::{HeaderName, HeaderValue, header},
};
use serde::{Deserialize, Serialize};
use services::auth::{self, LoginStep};
use utoipa::ToSchema;

use crate::{
    cookies::{challenge_cookie, session_cookie},
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, Client},
    state::AppState,
};

/// Login details.
#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Login name.
    email: String,
    /// Password.
    password: String,
}

/// What comes after a correct password.
#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    /// True when the person uses two-step sign-in: send the code from their app
    /// to `/auth/login/code` next. False when they are logged in already.
    code_needed: bool,
}

/// Logs in with email and password, and sets the session cookie.
///
/// For people with two-step sign-in, it sets a cookie that waits for the code
/// instead, for a few minutes.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses((status = 200, body = LoginResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn login(
    State(state): State<AppState>,
    Client(client): Client,
    ApiJson(body): ApiJson<LoginRequest>,
) -> ApiResult<([(HeaderName, HeaderValue); 1], Json<LoginResponse>)> {
    let secure = state.http.cookie_secure;
    let (cookie, code_needed) =
        match auth::login(&state.ctx, &body.email, body.password, &client).await? {
            LoginStep::SignedIn(session) => (
                session_cookie(&session.token, session.expires_at, secure)?,
                false,
            ),
            LoginStep::CodeNeeded(challenge) => (
                challenge_cookie(&challenge.token, challenge.expires_at, secure)?,
                true,
            ),
        };
    Ok((
        [(header::SET_COOKIE, cookie)],
        Json(LoginResponse { code_needed }),
    ))
}
