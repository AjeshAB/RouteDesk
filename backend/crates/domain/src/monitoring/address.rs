//! Which address of a link is pinged.

use std::net::IpAddr;

/// Finds the first address that can be pinged in the text of a link's static IP
/// addresses. People write several of them, ranges such as `203.0.113.8/29`, and
/// words in between.
pub fn first_static_address(text: &str) -> Option<IpAddr> {
    text.split(|letter: char| letter.is_whitespace() || ",;()".contains(letter))
        .filter_map(|word| word.split('/').next())
        .filter_map(|word| word.parse().ok())
        .find(is_pingable)
}

/// Whether an address can belong to a link. Addresses of the server itself and
/// of groups of computers cannot. Private ones can, because some customers are
/// reached through a VPN.
pub fn is_pingable(address: &IpAddr) -> bool {
    let address = address.to_canonical();
    let is_special = address.is_loopback()
        || address.is_unspecified()
        || address.is_multicast()
        || match address {
            IpAddr::V4(v4) => v4.is_broadcast() || v4.is_link_local(),
            IpAddr::V6(v6) => v6.is_unicast_link_local(),
        };
    !is_special
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(text: &str) -> Option<String> {
        first_static_address(text).map(|address| address.to_string())
    }

    #[test]
    fn finds_the_first_address_in_what_people_write() {
        assert_eq!(first("203.0.113.10").as_deref(), Some("203.0.113.10"));
        assert_eq!(
            first("WAN: 203.0.113.9/29, 203.0.113.10\n203.0.113.11").as_deref(),
            Some("203.0.113.9")
        );
        assert_eq!(first("asked the ISP on 1.2.2027"), None);
    }

    #[test]
    fn leaves_out_addresses_that_cannot_be_a_link() {
        assert_eq!(
            first("127.0.0.1 0.0.0.0 10.0.0.5").as_deref(),
            Some("10.0.0.5")
        );
        for address in [
            "255.255.255.255",
            "169.254.169.254",
            "::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(!is_pingable(&address.parse().unwrap()), "{address}");
        }
    }
}
