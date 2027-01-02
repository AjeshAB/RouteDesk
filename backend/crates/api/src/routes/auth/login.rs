//! `POST /api/auth/login`

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderName, HeaderValue, header},
    response::AppendHeaders,
};
use serde::{Deserialize, Serialize};
use services::auth::{self, LoginResult, LoginStep};
use utoipa::ToSchema;

use crate::{
    cookies::{challenge_cookie, device_cookie, read_device_mark, session_cookie},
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
    headers: HeaderMap,
    ApiJson(body): ApiJson<LoginRequest>,
) -> ApiResult<(
    AppendHeaders<[(HeaderName, HeaderValue); 2]>,
    Json<LoginResponse>,
)> {
    let secure = state.http.cookie_secure;
    // A browser that knew the password before is spared the limits that stop
    // strangers guessing from everywhere.
    let mark = read_device_mark(&headers, secure);
    let LoginResult { step, device_mark } =
        auth::login(&state.ctx, &body.email, body.password, &client, mark).await?;
    let (cookie, code_needed) = match step {
        LoginStep::SignedIn(session) => (
            session_cookie(&session.token, session.expires_at, secure)?,
            false,
        ),
        LoginStep::CodeNeeded(challenge) => (
            challenge_cookie(&challenge.token, challenge.expires_at, secure)?,
            true,
        ),
    };
    // Appended, because a plain list of headers would keep only the last one.
    Ok((
        AppendHeaders([
            (header::SET_COOKIE, cookie),
            (header::SET_COOKIE, device_cookie(&device_mark, secure)?),
        ]),
        Json(LoginResponse { code_needed }),
    ))
}
