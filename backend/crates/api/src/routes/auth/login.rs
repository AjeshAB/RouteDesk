//! `POST /api/auth/login`

use axum::{
    extract::State,
    http::{HeaderName, HeaderValue, StatusCode, header},
};
use serde::Deserialize;
use services::auth;
use utoipa::ToSchema;

use crate::{
    cookies::session_cookie,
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

/// Logs in with email and password, and sets the session cookie.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn login(
    State(state): State<AppState>,
    Client(client): Client,
    ApiJson(body): ApiJson<LoginRequest>,
) -> ApiResult<(StatusCode, [(HeaderName, HeaderValue); 1])> {
    let session = auth::login(&state.ctx, &body.email, body.password, &client).await?;
    let cookie = session_cookie(&session.token, session.expires_at, state.http.cookie_secure)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]))
}
