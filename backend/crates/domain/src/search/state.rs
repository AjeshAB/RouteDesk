//! Where the records of a search should stand, such as open tickets.

use std::str::FromStr;

use super::SearchKind;
use crate::{
    links::Stage, locations::LocationStatus, projects::ProjectStatus, shared::DomainError,
    tickets::StatusGroup,
};

/// Only records that stand here are found. What it means depends on the kind:
/// the stage of a link, the group of a ticket's status, or the status of a
/// project or location. It is checked in the query, so every record is looked
/// at and not only the best matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchState(&'static str);

impl SearchState {
    /// Checks that `state` is a stored value of `kind`. Other kinds have nothing
    /// to stand by, and the search has to know the kind.
    pub fn new(kind: Option<SearchKind>, state: &str) -> Result<Self, DomainError> {
        let stored = match kind {
            Some(SearchKind::Link) => Stage::from_str(state).map(Stage::as_str),
            Some(SearchKind::Ticket) => StatusGroup::from_str(state).map(StatusGroup::as_str),
            Some(SearchKind::Project) => ProjectStatus::from_str(state).map(ProjectStatus::as_str),
            Some(SearchKind::Location) => {
                LocationStatus::from_str(state).map(LocationStatus::as_str)
            }
            _ => {
                return Err(DomainError::field(
                    "state",
                    "Only links, tickets, projects and locations can be found by where they stand. Choose one of them.",
                ));
            }
        };
        stored.map(Self).map_err(|_| {
            DomainError::field(
                "state",
                "This is not a stage or status that these records can have.",
            )
        })
    }

    /// The stored form, as the query compares it.
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_states_of_each_kind() {
        let state = |kind, text| {
            SearchState::new(Some(kind), text)
                .ok()
                .map(|state| state.as_str())
        };
        assert_eq!(state(SearchKind::Ticket, "open"), Some("open"));
        assert_eq!(state(SearchKind::Link, "live"), Some("live"));
        assert_eq!(state(SearchKind::Project, "on_hold"), Some("on_hold"));
        assert_eq!(state(SearchKind::Location, "planned"), Some("planned"));
    }

    #[test]
    fn refuses_states_of_another_kind_or_no_kind() {
        assert!(SearchState::new(Some(SearchKind::Ticket), "live").is_err());
        assert!(SearchState::new(Some(SearchKind::Link), "open").is_err());
        assert!(SearchState::new(Some(SearchKind::Isp), "active").is_err());
        assert!(SearchState::new(None, "open").is_err());
    }
}
