//! The session cookie, the cookie of a login that waits for its code, and the
//! mark of a browser that logged in before.

use axum::http::{HeaderMap, HeaderValue, header};
use chrono::{DateTime, Utc};

use crate::error::ApiError;

/// Name of the cookie that holds the session's secret.
const SESSION_COOKIE: &str = "routedesk_session";
/// The same over HTTPS. Browsers keep a `__Host-` cookie only if it is secure,
/// set by this very host and valid for every path, so a neighbouring subdomain
/// cannot slip its own session into a visitor's browser.
const SECURE_SESSION_COOKIE: &str = "__Host-routedesk_session";

/// Name of the cookie that holds a correct password's wait for its code.
const CHALLENGE_COOKIE: &str = "routedesk_login_code";
/// The same over HTTPS, for the same reason as [`SECURE_SESSION_COOKIE`].
const SECURE_CHALLENGE_COOKIE: &str = "__Host-routedesk_login_code";

/// Name of the cookie that marks a browser which gave an account's right
/// password before, so that strangers' guesses cannot lock it out.
const DEVICE_COOKIE: &str = "routedesk_device";
/// The same over HTTPS, for the same reason as [`SECURE_SESSION_COOKIE`].
const SECURE_DEVICE_COOKIE: &str = "__Host-routedesk_device";

/// Which of the cookies.
#[derive(Clone, Copy)]
enum Cookie {
    /// The session.
    Session,
    /// A correct password waiting for its code.
    Challenge,
    /// A browser that logged in before.
    Device,
}

/// The cookie's name, which depends on whether it is sent only over HTTPS.
fn cookie_name(cookie: Cookie, secure: bool) -> &'static str {
    match (cookie, secure) {
        (Cookie::Session, true) => SECURE_SESSION_COOKIE,
        (Cookie::Session, false) => SESSION_COOKIE,
        (Cookie::Challenge, true) => SECURE_CHALLENGE_COOKIE,
        (Cookie::Challenge, false) => CHALLENGE_COOKIE,
        (Cookie::Device, true) => SECURE_DEVICE_COOKIE,
        (Cookie::Device, false) => DEVICE_COOKIE,
    }
}

/// Reads the session's secret from a request.
pub fn read_session_token(headers: &HeaderMap, secure: bool) -> Option<&str> {
    read_cookie(headers, cookie_name(Cookie::Session, secure))
}

/// Reads the secret of a login that waits for its code.
pub fn read_challenge_token(headers: &HeaderMap, secure: bool) -> Option<&str> {
    read_cookie(headers, cookie_name(Cookie::Challenge, secure))
}

/// Reads the mark of a browser that logged in before.
pub fn read_device_mark(headers: &HeaderMap, secure: bool) -> Option<&str> {
    read_cookie(headers, cookie_name(Cookie::Device, secure))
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
    build(Cookie::Session, token, max_age, secure)
}

/// Builds the header that removes the session from the browser.
pub fn clear_session_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    build(Cookie::Session, "", 0, secure)
}

/// Builds the header that keeps a correct password's wait for its code.
pub fn challenge_cookie(
    token: &str,
    expires_at: DateTime<Utc>,
    secure: bool,
) -> Result<HeaderValue, ApiError> {
    let max_age = (expires_at - Utc::now()).num_seconds().max(0);
    build(Cookie::Challenge, token, max_age, secure)
}

/// Builds the header that removes the wait for a code, once it is over.
pub fn clear_challenge_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    build(Cookie::Challenge, "", 0, secure)
}

/// Builds the header that marks this browser as one that logged in before.
///
/// It stays after logging out, because it only spares the browser the limits
/// meant for strangers' guesses.
pub fn device_cookie(mark: &str, secure: bool) -> Result<HeaderValue, ApiError> {
    let max_age = services::auth::KNOWN_DEVICE_DAYS * 24 * 60 * 60;
    build(Cookie::Device, mark, max_age, secure)
}

/// `HttpOnly` keeps the secret away from scripts. `SameSite=Lax` keeps other
/// sites from sending it along with their own requests.
fn build(cookie: Cookie, token: &str, max_age: i64, secure: bool) -> Result<HeaderValue, ApiError> {
    let name = cookie_name(cookie, secure);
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
        assert_eq!(read_session_token(&headers, false), Some("abc"));
        assert_eq!(read_session_token(&headers, true), None);
    }

    #[test]
    fn keeps_the_session_and_the_wait_for_a_code_apart() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("routedesk_login_code=def; routedesk_session=abc"),
        );
        assert_eq!(read_session_token(&headers, false), Some("abc"));
        assert_eq!(read_challenge_token(&headers, false), Some("def"));
        let expires = Utc::now() + chrono::Duration::minutes(10);
        let cookie = challenge_cookie("def", expires, true).unwrap();
        assert!(
            cookie
                .to_str()
                .unwrap()
                .starts_with("__Host-routedesk_login_code=def; Path=/;")
        );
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
    fn keeps_the_device_mark_apart() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("routedesk_device=ghi; routedesk_session=abc"),
        );
        assert_eq!(read_device_mark(&headers, false), Some("ghi"));
        assert_eq!(read_device_mark(&headers, true), None);
        let cookie = device_cookie("ghi", true).unwrap();
        assert!(
            cookie
                .to_str()
                .unwrap()
                .starts_with("__Host-routedesk_device=ghi; Path=/;")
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
