//! What somebody typed into the search.

use crate::shared::DomainError;

/// Shorter text would match nearly everything.
const MIN_LENGTH: usize = 2;
/// Longest text. Nobody types more, and each word costs time.
const MAX_LENGTH: usize = 200;
/// Most words that are looked at.
const MAX_WORDS: usize = 10;
/// Digits that make a word a phone number or the like.
const LONG_NUMBER: usize = 5;

/// Words to search for. A record matches if it has all of them, in any order
/// and in any of its fields, so "jio kochi" finds the Jio link in Kochi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchText {
    phrase: String,
    words: Vec<String>,
}

impl SearchText {
    /// Splits text into words.
    pub fn new(text: &str) -> Result<Self, DomainError> {
        let all: Vec<&str> = text.split_whitespace().collect();
        let phrase = all.join(" ");
        let length = phrase.chars().count();
        if length < MIN_LENGTH {
            return Err(DomainError::field("text", "Type at least 2 characters."));
        }
        if length > MAX_LENGTH {
            return Err(DomainError::field(
                "text",
                "This is too long. Search for a few words of it.",
            ));
        }
        let mut words: Vec<String> = Vec::new();
        for word in all {
            let word = word.to_lowercase();
            if !words.contains(&word) {
                words.push(word);
            }
        }
        words.truncate(MAX_WORDS);
        Ok(Self { phrase, words })
    }

    /// No words, which every record matches. Only for a search that is narrowed
    /// down otherwise, such as open tickets, because it would find everything.
    pub fn nothing() -> Self {
        Self {
            phrase: String::new(),
            words: Vec::new(),
        }
    }

    /// The words, in lower case and without repeats.
    pub fn words(&self) -> &[String] {
        &self.words
    }

    /// A pattern for SQL's `LIKE` for each word, which finds it anywhere.
    pub fn word_patterns(&self) -> Vec<String> {
        self.words
            .iter()
            .map(|word| format!("%{}%", escape_pattern(word)))
            .collect()
    }

    /// Whether a word is a long number, see [`is_long_number`].
    pub fn has_long_number(&self) -> bool {
        self.words.iter().any(|word| is_long_number(word))
    }

    /// The whole text as a pattern for SQL's `LIKE`, without wildcards.
    pub fn phrase_pattern(&self) -> String {
        escape_pattern(&self.phrase)
    }
}

/// Whether a word has so many digits that it is likely a phone number or a
/// hardware address. Those are written with and without separators, so they are
/// compared without them as well. For other words, that would find letters of
/// two neighbouring words.
pub(super) fn is_long_number(word: &str) -> bool {
    word.chars().filter(char::is_ascii_digit).count() >= LONG_NUMBER
}

/// Makes `%` and `_` stand for themselves.
fn escape_pattern(text: &str) -> String {
    text.replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_text_into_different_words() {
        let text = SearchText::new("  Jio   kochi JIO ").unwrap();
        assert_eq!(text.words(), ["jio", "kochi"]);
        assert_eq!(text.phrase_pattern(), "Jio kochi JIO");
    }

    #[test]
    fn wildcards_stand_for_themselves() {
        let text = SearchText::new(r"50%_a\b").unwrap();
        assert_eq!(text.word_patterns(), [r"%50\%\_a\\b%"]);
    }

    #[test]
    fn refuses_text_that_is_too_short_or_too_long() {
        assert!(SearchText::new(" a ").is_err());
        assert!(SearchText::new(&"a".repeat(201)).is_err());
        assert!(SearchText::new("ab").is_ok());
    }

    #[test]
    fn nothing_has_no_words() {
        let text = SearchText::nothing();
        assert!(text.word_patterns().is_empty());
        assert_eq!(text.phrase_pattern(), "");
    }
}
