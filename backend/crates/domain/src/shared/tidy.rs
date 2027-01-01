//! Cleaning what people type.

/// Trims optional text. Blank text counts as not filled in, so the database
/// never holds two kinds of "empty".
pub fn tidy(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

/// Trims text that has to be filled in.
pub fn tidy_required(value: &str) -> String {
    value.trim().to_owned()
}

/// Cleans every entry and leaves out empty and repeated ones.
pub fn tidy_list(list: &[String], clean: impl Fn(&str) -> String) -> Vec<String> {
    let mut kept = Vec::new();
    for entry in list.iter().map(|entry| clean(entry)) {
        if !entry.is_empty() && !kept.contains(&entry) {
            kept.push(entry);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_text_counts_as_empty() {
        assert_eq!(tidy(Some("  ".to_owned())), None);
        assert_eq!(tidy(Some(" a ".to_owned())), Some("a".to_owned()));
    }
}
