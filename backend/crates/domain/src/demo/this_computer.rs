//! Telling whether an address points at this computer.
//!
//! Demo logins share a public password, so they may only be used where nobody
//! else can reach them.

/// Hosts that only this computer can reach.
const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// Whether an address such as `http://localhost:3000` is this computer.
pub fn is_on_this_computer(address: &str) -> bool {
    LOCAL_HOSTS.contains(&host_of(address))
}

/// Whether a database address is on this computer. An address without a host,
/// such as `postgres:///routedesk`, uses this computer's socket.
pub fn is_database_on_this_computer(url: &str) -> bool {
    host_of(url).is_empty() || is_on_this_computer(url)
}

/// The host of an address, without user name, password or port.
fn host_of(address: &str) -> &str {
    let authority = address.split_once("://").map_or(address, |(_, rest)| rest);
    let authority = authority.split(['/', '?']).next().unwrap_or_default();
    // The password may hold any character, so the host starts after the last `@`.
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    // An IPv6 address keeps its brackets, and its colons are not a port.
    match authority.split_once(']') {
        Some((address, _)) => &authority[..=address.len()],
        None => authority.split(':').next().unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_this_computer() {
        assert!(is_on_this_computer("http://localhost:3000"));
        assert!(is_on_this_computer("http://127.0.0.1"));
        assert!(is_on_this_computer("http://[::1]:3000"));
        assert!(!is_on_this_computer("https://desk.example.com"));
        assert!(!is_on_this_computer("https://localhost.example.com"));
    }

    #[test]
    fn knows_a_database_on_this_computer() {
        assert!(is_database_on_this_computer(
            "postgres://routedesk:routedesk@localhost:5433/routedesk"
        ));
        assert!(is_database_on_this_computer(
            "postgres://me@[::1]/routedesk"
        ));
        assert!(is_database_on_this_computer("postgres:///routedesk"));
        assert!(!is_database_on_this_computer(
            "postgres://routedesk:p@ss@db.example.com:5432/routedesk"
        ));
        assert!(!is_database_on_this_computer(
            "postgres://routedesk:localhost@db.example.com/routedesk"
        ));
    }
}
