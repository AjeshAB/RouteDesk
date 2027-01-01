//! The addresses that emails about a ticket go to.

use crate::{
    shared::DomainError,
    users::{looks_like_email, normalise_email},
};

/// Most addresses of one ticket.
const MAX_ADDRESSES: usize = 20;

/// Cleans and checks addresses, and keeps each once.
pub fn checked_addresses(addresses: &[String]) -> Result<Vec<String>, DomainError> {
    let mut checked: Vec<String> = Vec::new();
    for address in addresses {
        let address = normalise_email(address);
        if address.is_empty() || checked.contains(&address) {
            continue;
        }
        if !looks_like_email(&address) || address.len() > 254 {
            return Err(DomainError::field(
                "addresses",
                format!("{address} is not a valid email address."),
            ));
        }
        checked.push(address);
    }
    if checked.len() > MAX_ADDRESSES {
        return Err(DomainError::field(
            "addresses",
            format!("Enter at most {MAX_ADDRESSES} addresses."),
        ));
    }
    Ok(checked)
}

/// Adds the address of somebody who wrote in a ticket. Returns nothing if there is
/// nothing to change.
pub fn add_address(addresses: &[String], address: &str) -> Option<Vec<String>> {
    let address = normalise_email(address);
    if addresses.contains(&address) || addresses.len() >= MAX_ADDRESSES {
        return None;
    }
    Some(addresses.iter().cloned().chain([address]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_each_address_once() {
        let list = |items: &[&str]| -> Vec<String> {
            items.iter().map(|item| (*item).to_owned()).collect()
        };
        let checked = checked_addresses(&list(&[" Ravi@Example.com", "ravi@example.com", ""]));
        assert_eq!(checked.unwrap(), ["ravi@example.com"]);
        assert!(checked_addresses(&list(&["ravi"])).is_err());
        assert_eq!(add_address(&list(&["a@b.example"]), "A@b.example"), None);
        let more = add_address(&list(&["a@b.example"]), "c@d.example").unwrap();
        assert_eq!(more, ["a@b.example", "c@d.example"]);
    }
}
