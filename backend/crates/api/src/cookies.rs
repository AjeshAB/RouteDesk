//! The session cookie.

use axum::http::{HeaderMap, HeaderValue, header};
use chrono::{DateTime, Utc};

use crate::error::ApiError;

/// Name of the cookie that holds the session's secret.
const SESSION_COOKIE: &str = "routedesk_session";

/// Name of the cookie that holds a correct password's wait for its code.
const CHALLENGE_COOKIE: &str = "routedesk_login_code";

/// Reads the session's secret from a request.
pub fn read_session_token(headers: &HeaderMap) -> Option<&str> {
    read_cookie(headers, SESSION_COOKIE)
}

/// Reads the secret of a login that waits for its code.
pub fn read_challenge_token(headers: &HeaderMap) -> Option<&str> {
    read_cookie(headers, CHALLENGE_COOKIE)
}

/// Finds one cookie among all that a request carries.
fn read_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(found, _)| *found == name)
        .map(|(_, token)| token)
}

/// Builds the header that stores the session in the browser.
///
/// The cookie lives as long as the session can at most. The shorter limit for
/// unused sessions is enforced on the server, so the cookie needs no renewal.
pub fn session_cookie(
    token: &str,
    expires_at: DateTime<Utc>,
    secure: bool,
) -> Result<HeaderValue, ApiError> {
    let max_age = (expires_at - Utc::now()).num_seconds().max(0);
    build(SESSION_COOKIE, token, max_age, secure)
}

/// Builds the header that removes the session from the browser.
pub fn clear_session_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    build(SESSION_COOKIE, "", 0, secure)
}

/// Builds the header that keeps a correct password's wait for its code.
pub fn challenge_cookie(
    token: &str,
    expires_at: DateTime<Utc>,
    secure: bool,
) -> Result<HeaderValue, ApiError> {
    let max_age = (expires_at - Utc::now()).num_seconds().max(0);
    build(CHALLENGE_COOKIE, token, max_age, secure)
}

/// Builds the header that removes the wait for a code, once it is over.
pub fn clear_challenge_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    build(CHALLENGE_COOKIE, "", 0, secure)
}

/// `HttpOnly` keeps the secret away from scripts. `SameSite=Lax` keeps other
/// sites from sending it along with their own requests.
fn build(name: &str, token: &str, max_age: i64, secure: bool) -> Result<HeaderValue, ApiError> {
    let secure = if secure { "; Secure" } else { "" };
    let cookie =
        format!("{name}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}");
    HeaderValue::from_str(&cookie)
        .map_err(|error| services::ServiceError::Internal(format!("cookie: {error}")).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_session_among_other_cookies() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("theme=light; routedesk_session=abc; x=y"),
        );
        assert_eq!(read_session_token(&headers), Some("abc"));
    }

    #[test]
    fn keeps_the_session_and_the_wait_for_a_code_apart() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("routedesk_login_code=def; routedesk_session=abc"),
        );
        assert_eq!(read_session_token(&headers), Some("abc"));
        assert_eq!(read_challenge_token(&headers), Some("def"));
    }

    #[test]
    fn secure_flag_follows_the_setting() {
        let expires = Utc::now() + chrono::Duration::days(1);
        let cookie = |secure| session_cookie("abc", expires, secure).unwrap();
        assert!(cookie(true).to_str().unwrap().ends_with("; Secure"));
        assert!(!cookie(false).to_str().unwrap().contains("Secure"));
    }
}
