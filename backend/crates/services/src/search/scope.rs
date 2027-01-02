//! What a person may find.

use db::search::SearchScope;
use domain::{
    access::{Actor, catalogue::charges},
    charges::ChargeSide,
    expenses::ExpenseKind,
    fields::{FieldType, RecordFields},
    files::FileAudience,
    search::{SearchPage, SearchText},
};

/// Describes a search for a person. The details differ from kind to kind, see
/// [`searched_keys`].
pub(super) fn scope_for(actor: &Actor, text: &SearchText, limit: i64) -> SearchScope {
    let audiences = [
        FileAudience::Customer,
        FileAudience::Staff,
        FileAudience::Costs,
    ];
    let sides = [
        (ChargeSide::Customer, charges::VIEW),
        (ChargeSide::Isp, charges::VIEW_COSTS),
    ];
    SearchScope {
        words: text.word_patterns(),
        phrase: text.phrase_pattern(),
        ignores_separators: text.has_long_number(),
        state: None,
        limit,
        visible_to: actor.limited_to(),
        pages: SearchPage::open_to(actor)
            .into_iter()
            .map(|page| page.as_str().to_owned())
            .collect(),
        detail_keys: Vec::new(),
        audiences: audiences
            .into_iter()
            .filter(|audience| audience.includes(actor))
            .map(|audience| audience.as_str().to_owned())
            .collect(),
        charge_sides: sides
            .into_iter()
            .filter(|(_, permission)| actor.require(*permission).is_ok())
            .map(|(side, _)| side.as_str().to_owned())
            .collect(),
        expense_kinds: ExpenseKind::ALL
            .into_iter()
            .filter(|kind| actor.require(kind.view()).is_ok())
            .map(|kind| kind.as_str().to_owned())
            .collect(),
    }
}

/// The details to search: those that are on the person's screen. "true" and
/// "false" are left out, because nobody searches for them.
pub(super) fn searched_keys(fields: &RecordFields) -> Vec<String> {
    fields
        .iter()
        .filter(|field| field.rule.is_shown && field.field_type != FieldType::YesNo)
        .map(|field| field.key.clone())
        .collect()
}
