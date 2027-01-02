//! The session cookie.

use axum::http::{HeaderMap, HeaderValue, header};
use chrono::{DateTime, Utc};

use crate::error::ApiError;

/// Name of the cookie that holds the session's secret.
const SESSION_COOKIE: &str = "routedesk_session";
/// The same over HTTPS. Browsers keep a `__Host-` cookie only if it is secure,
/// set by this very host and valid for every path, so a neighbouring subdomain
/// cannot slip its own session into a visitor's browser.
const SECURE_SESSION_COOKIE: &str = "__Host-routedesk_session";

/// The cookie's name, which depends on whether it is sent only over HTTPS.
fn cookie_name(secure: bool) -> &'static str {
    if secure {
        SECURE_SESSION_COOKIE
    } else {
        SESSION_COOKIE
    }
}

/// Reads the session's secret from a request.
pub fn read_session_token(headers: &HeaderMap, secure: bool) -> Option<&str> {
    let name = cookie_name(secure);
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
    build(token, max_age, secure)
}

/// Builds the header that removes the session from the browser.
pub fn clear_session_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    build("", 0, secure)
}

/// `HttpOnly` keeps the secret away from scripts. `SameSite=Lax` keeps other
/// sites from sending it along with their own requests.
fn build(token: &str, max_age: i64, secure: bool) -> Result<HeaderValue, ApiError> {
    let name = cookie_name(secure);
    let secure = if secure { "; Secure" } else { "" };
    let cookie =
        format!("{name}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}");
    HeaderValue::from_str(&cookie).map_err(|error| {
        services::ServiceError::Internal(format!("session cookie: {error}")).into()
    })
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
        assert_eq!(read_session_token(&headers, false), Some("abc"));
        assert_eq!(read_session_token(&headers, true), None);
    }

    #[test]
    fn secure_sessions_cannot_come_from_another_subdomain() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("__Host-routedesk_session=abc"),
        );
        assert_eq!(read_session_token(&headers, true), Some("abc"));
        let expires = Utc::now() + chrono::Duration::days(1);
        let cookie = session_cookie("abc", expires, true).unwrap();
        assert!(
            cookie
                .to_str()
                .unwrap()
                .starts_with("__Host-routedesk_session=abc; Path=/;")
        );
    }

    #[test]
    fn secure_flag_follows_the_setting() {
        let expires = Utc::now() + chrono::Duration::days(1);
        let cookie = |secure| session_cookie("abc", expires, secure).unwrap();
        assert!(cookie(true).to_str().unwrap().ends_with("; Secure"));
        assert!(!cookie(false).to_str().unwrap().contains("Secure"));
    }
}
