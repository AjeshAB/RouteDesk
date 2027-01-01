//! Working out where a request came from.

use std::{convert::Infallible, net::SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{HeaderMap, header, request::Parts},
};
use domain::sessions::ClientInfo;

use crate::state::AppState;

/// Browsers send far less. Longer values are cut so they cannot fill the table.
const MAX_USER_AGENT_LENGTH: usize = 300;

/// The caller's IP address and browser.
pub struct Client(pub ClientInfo);

impl FromRequestParts<AppState> for Client {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let socket_ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip().to_string());
        let ip = forwarded_ip(&parts.headers, state.http.trusted_proxy_hops)
            .or(socket_ip)
            .unwrap_or_else(|| "unknown".to_owned());
        let user_agent = parts
            .headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .chars()
            .take(MAX_USER_AGENT_LENGTH)
            .collect();
        Ok(Self(ClientInfo { ip, user_agent }))
    }
}

/// Reads the visitor's address from `X-Forwarded-For`.
///
/// Every reverse proxy adds the address it saw to the end, so counting from the end by
/// the number of our own proxies gives an address a visitor cannot fake.
/// Anything further left could have been sent by the visitor.
fn forwarded_ip(headers: &HeaderMap, trusted_hops: usize) -> Option<String> {
    let addresses: Vec<&str> = headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .collect();
    let index = addresses.len().checked_sub(trusted_hops.max(1))?;
    if trusted_hops == 0 {
        return None;
    }
    let ip: std::net::IpAddr = addresses[index].parse().ok()?;
    Some(ip.to_canonical().to_string())
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(value: &'static str) -> HeaderMap {
        HeaderMap::from_iter([(
            "x-forwarded-for".parse().unwrap(),
            HeaderValue::from_static(value),
        )])
    }

    #[test]
    fn ignores_the_header_without_a_trusted_proxy() {
        assert_eq!(forwarded_ip(&headers("203.0.113.9"), 0), None);
    }

    #[test]
    fn ignores_addresses_the_visitor_made_up() {
        let forged = headers("1.1.1.1, 203.0.113.9");
        assert_eq!(forwarded_ip(&forged, 1).as_deref(), Some("203.0.113.9"));
    }

    #[test]
    fn needs_as_many_addresses_as_proxies() {
        assert_eq!(forwarded_ip(&headers("203.0.113.9"), 2), None);
    }
}
