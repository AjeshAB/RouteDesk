//! Matches, and why they matched.

use std::collections::BTreeMap;

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{SearchKind, SearchPage, SearchText, fact_labels::fact_label, text::is_long_number};
use crate::fields::RecordFields;

/// Characters to show before and after the word in a long text.
const SNIPPET_BEFORE: usize = 40;
const SNIPPET_AFTER: usize = 80;

/// The page that a match opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct SearchTarget {
    /// Kind of page.
    pub page: SearchPage,
    /// Id of its record.
    pub id: Uuid,
}

/// The fact that a match was found by, if its name does not show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SearchReason {
    /// What it is called, such as "Circuit ID".
    pub label: String,
    /// Its value. Only the part around the word if it is long.
    pub value: String,
}

/// One match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SearchHit {
    /// Id of the record that matched.
    pub id: Uuid,
    /// The page to open for it.
    pub target: SearchTarget,
    /// Its name.
    pub title: String,
    /// Its code or number, if it has one.
    pub code: Option<String>,
    /// Where it belongs, such as the project and location of a link.
    pub context: Option<String>,
    /// Where it stands: the stored status of a project or location, the stage of
    /// a link, the name of a ticket's status, or `inactive` for what is switched
    /// off.
    pub status: Option<String>,
    /// Why it matched.
    pub reason: Option<SearchReason>,
}

/// Matches of one kind, best first.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SearchGroup {
    /// What they are.
    pub kind: SearchKind,
    /// How many there are, which can be more than `hits` holds.
    pub total: i64,
    /// The best ones.
    pub hits: Vec<SearchHit>,
    /// How well the best one fits. See [`FoundRecord::rank`].
    #[serde(skip)]
    pub rank: i32,
}

/// A match as the database finds it.
#[derive(Debug, Clone)]
pub struct FoundRecord {
    /// Id of the record.
    pub id: Uuid,
    /// The page to open for it.
    pub target: SearchTarget,
    /// Its name.
    pub title: String,
    /// Its code or number.
    pub code: Option<String>,
    /// Where it belongs.
    pub context: Option<String>,
    /// Where it stands.
    pub status: Option<String>,
    /// Its other facts that were searched, by key.
    pub facts: BTreeMap<String, String>,
    /// Its optional details that were searched, by key.
    pub details: BTreeMap<String, String>,
    /// How well it fits: 0 if its name or code is what was typed, 1 if one of
    /// them starts with it, 2 if the name contains it, 3 if every word is in what
    /// people see of it, and 4 if a word is only in another fact.
    pub rank: i32,
}

impl FoundRecord {
    /// Turns it into what people see. `fields` names its optional details.
    pub fn into_hit(self, text: &SearchText, fields: Option<&RecordFields>) -> SearchHit {
        let reason = self.reason(text, fields);
        SearchHit {
            id: self.id,
            target: self.target,
            title: self.title,
            code: self.code,
            context: self.context,
            status: self.status,
            reason,
        }
    }

    /// Finds a fact with the first word that is not on screen already.
    fn reason(&self, text: &SearchText, fields: Option<&RecordFields>) -> Option<SearchReason> {
        let shown = [Some(&self.title), self.code.as_ref(), self.context.as_ref()];
        let word = text.words().iter().find(|word| {
            !shown
                .iter()
                .flatten()
                .any(|value| value.to_lowercase().contains(word.as_str()))
        })?;
        let facts = self
            .facts
            .iter()
            .map(|(key, value)| (fact_label(key).unwrap_or(key), value));
        let details = self.details.iter().filter_map(|(key, value)| {
            let field = fields?.find(key)?;
            Some((field.label.as_str(), value))
        });
        facts
            .chain(details)
            .find(|(_, value)| has_word(value, word))
            .map(|(label, value)| SearchReason {
                label: label.to_owned(),
                value: snippet(value, word),
            })
    }
}

/// Whether a value has the word, without separators if it is a long number. The
/// queries of `db::search` compare in the same way.
fn has_word(value: &str, word: &str) -> bool {
    let value = value.to_lowercase();
    value.contains(word)
        || (is_long_number(word) && value.replace([' ', '-', '(', ')', ':'], "").contains(word))
}

/// Cuts a long text to the part around a word, on one line.
fn snippet(value: &str, word: &str) -> String {
    let line = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let letters: Vec<char> = line.chars().collect();
    if letters.len() <= SNIPPET_BEFORE + SNIPPET_AFTER {
        return line;
    }
    // Counted in letters, because a byte position can lie inside one.
    let lower = line.to_lowercase();
    let position = lower
        .find(word)
        .map_or(0, |at| lower[..at].chars().count())
        .min(letters.len());
    let start = position.saturating_sub(SNIPPET_BEFORE);
    let end = (position + SNIPPET_AFTER).min(letters.len());
    let part: String = letters[start..end].iter().collect();
    format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        part.trim(),
        if end < letters.len() { "…" } else { "" }
    )
}

/// Puts the kind with the best match first, so that a typed code is at the top.
/// Otherwise the kinds keep their order.
pub fn sort_groups(groups: &mut [SearchGroup]) {
    groups.sort_by_key(|group| group.rank);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::RecordKind;

    fn link() -> FoundRecord {
        let pairs = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect()
        };
        FoundRecord {
            id: Uuid::nil(),
            target: SearchTarget {
                page: SearchPage::Link,
                id: Uuid::nil(),
            },
            title: "Jio, Primary".to_owned(),
            code: Some("K-0001".to_owned()),
            context: Some("Acme, Kochi".to_owned()),
            status: None,
            facts: pairs(&[("circuit_id", "CKT-77")]),
            details: pairs(&[("installer_phone", "+91 98470 12345")]),
            rank: 3,
        }
    }

    fn reason(typed: &str) -> Option<(String, String)> {
        let fields = RecordFields::new(RecordKind::Link, &[], &[]);
        let text = SearchText::new(typed).unwrap();
        let hit = link().into_hit(&text, Some(&fields));
        hit.reason.map(|reason| (reason.label, reason.value))
    }

    #[test]
    fn says_what_matched_unless_it_is_on_screen() {
        assert_eq!(reason("jio kochi k-0001"), None);
        let circuit = ("Circuit ID".to_owned(), "CKT-77".to_owned());
        assert_eq!(reason("jio ckt"), Some(circuit));
        let phone = ("Installer phone".to_owned(), "+91 98470 12345".to_owned());
        assert_eq!(reason("9847012345"), Some(phone));
    }

    #[test]
    fn cuts_long_text_around_the_word() {
        let long = format!("{} the ROUTER is off {}", "é ".repeat(80), "b ".repeat(80));
        let cut = snippet(&long, "router");
        assert!(cut.starts_with('…') && cut.ends_with('…'), "{cut}");
        assert!(cut.contains("the ROUTER is off"), "{cut}");
        assert!(cut.chars().count() <= SNIPPET_BEFORE + SNIPPET_AFTER + 2);
        assert_eq!(snippet("two\nlines", "two"), "two lines");
    }

    #[test]
    fn the_kind_with_the_best_match_comes_first() {
        let group = |kind, rank| SearchGroup {
            kind,
            total: 1,
            hits: Vec::new(),
            rank,
        };
        let mut groups = [
            group(SearchKind::Project, 3),
            group(SearchKind::Location, 3),
            group(SearchKind::Link, 0),
        ];
        sort_groups(&mut groups);
        let kinds = groups.map(|group| group.kind);
        assert_eq!(
            kinds,
            [SearchKind::Link, SearchKind::Project, SearchKind::Location]
        );
    }
}
