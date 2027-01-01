//! Free labels on tickets.

use crate::shared::DomainError;

/// Most tags of one ticket.
const MAX_TAGS: usize = 20;
/// Longest tag.
const MAX_LENGTH: usize = 30;

/// Cleans tags and sorts them. A tag that is in use already, in other capital
/// letters, takes over that spelling, so that there are never two of it.
pub fn checked_tags(tags: &[String], known: &[String]) -> Result<Vec<String>, DomainError> {
    let mut checked: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");
        if tag.is_empty() {
            continue;
        }
        if tag.chars().count() > MAX_LENGTH {
            return Err(DomainError::field(
                "tags",
                format!("Use {MAX_LENGTH} characters or fewer for a tag."),
            ));
        }
        let lowercase = tag.to_lowercase();
        let is_same = |other: &&String| other.to_lowercase() == lowercase;
        if checked.iter().any(|other| is_same(&other)) {
            continue;
        }
        checked.push(known.iter().find(is_same).cloned().unwrap_or(tag));
    }
    if checked.len() > MAX_TAGS {
        return Err(DomainError::field(
            "tags",
            format!("Use {MAX_TAGS} tags or fewer."),
        ));
    }
    checked.sort_by_key(|tag| tag.to_lowercase());
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_only_one_spelling_of_a_tag() {
        let tags = ["  vip ", "VIP", "Road  works", ""].map(ToOwned::to_owned);
        let checked = checked_tags(&tags, &["Vip".to_owned()]);
        assert_eq!(checked.unwrap(), ["Road works", "Vip"]);
        assert!(checked_tags(&["x".repeat(31)], &[]).is_err());
    }
}
