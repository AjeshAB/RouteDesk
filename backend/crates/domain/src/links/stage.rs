//! The stages of a link and who may move it between them.

use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    access::{Permission, catalogue::links},
    shared::{DomainError, tidy},
};

/// Where a link stands between the first request and its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Asked for.
    Requested,
    /// Being checked: can an ISP deliver here?
    Feasibility,
    /// Waiting for approval of the order.
    Ordered,
    /// Being installed.
    Installation,
    /// Installed, and being checked by the network team.
    NocCheck,
    /// In use.
    Live,
    /// Switched off for now.
    Blocked,
    /// No ISP can deliver here.
    NotFeasible,
    /// Ended.
    Terminated,
}

impl Stage {
    /// Every stage, in order.
    pub const ALL: [Self; 9] = [
        Self::Requested,
        Self::Feasibility,
        Self::Ordered,
        Self::Installation,
        Self::NocCheck,
        Self::Live,
        Self::Blocked,
        Self::NotFeasible,
        Self::Terminated,
    ];

    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Feasibility => "feasibility",
            Self::Ordered => "ordered",
            Self::Installation => "installation",
            Self::NocCheck => "noc_check",
            Self::Live => "live",
            Self::Blocked => "blocked",
            Self::NotFeasible => "not_feasible",
            Self::Terminated => "terminated",
        }
    }

    /// Its name on screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::Requested => "Requested",
            Self::Feasibility => "Feasibility check",
            Self::Ordered => "Waiting for approval",
            Self::Installation => "Installation",
            Self::NocCheck => "Network check",
            Self::Live => "Live",
            Self::Blocked => "Blocked",
            Self::NotFeasible => "Not feasible",
            Self::Terminated => "Terminated",
        }
    }

    /// How far along the way to a working link this is. `None` for stages that
    /// are not on it.
    pub fn step_to_live(self) -> Option<usize> {
        let path = &Self::ALL[..6];
        path.iter().position(|stage| *stage == self)
    }

    /// Whether the link is over. It then no longer takes up its role, so that
    /// another link can become Primary.
    pub fn is_end(self) -> bool {
        matches!(self, Self::NotFeasible | Self::Terminated)
    }

    /// The stored forms of all stages at which a link is over.
    pub fn end_keys() -> Vec<String> {
        Self::ALL
            .into_iter()
            .filter(|stage| stage.is_end())
            .map(|stage| stage.as_str().to_owned())
            .collect()
    }
}

impl FromStr for Stage {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|stage| stage.as_str() == value)
            .ok_or_else(|| format!("unknown stage {value:?}"))
    }
}

/// A step that a link can take.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct StageMove {
    /// Stage the link has to be in.
    #[serde(skip)]
    pub from: Stage,
    /// Stage it moves to.
    pub to: Stage,
    /// What the button says.
    pub label: &'static str,
    /// Whether the person has to say why.
    pub needs_note: bool,
    /// Who may do it.
    #[serde(skip)]
    pub permission: Permission,
}

/// Shorthand for one line of the table below.
const fn step(
    from: Stage,
    to: Stage,
    label: &'static str,
    needs_note: bool,
    permission: Permission,
) -> StageMove {
    StageMove {
        from,
        to,
        label,
        needs_note,
        permission,
    }
}

/// Every allowed step. Steps back and endings need a reason, because someone
/// else has to act on them.
#[rustfmt::skip]
const MOVES: &[StageMove] = &[
    step(Stage::Requested, Stage::Feasibility, "Start feasibility check", false, links::EDIT),
    step(Stage::Feasibility, Stage::Ordered, "Feasible, send order for approval", false, links::EDIT),
    step(Stage::Feasibility, Stage::NotFeasible, "Not feasible", true, links::EDIT),
    step(Stage::Ordered, Stage::Installation, "Approve order", false, links::APPROVE_ORDER),
    step(Stage::Ordered, Stage::Feasibility, "Refuse order", true, links::APPROVE_ORDER),
    step(Stage::Installation, Stage::NocCheck, "Installation complete", false, links::UPDATE_DELIVERY),
    step(Stage::Installation, Stage::Feasibility, "Installation failed", true, links::UPDATE_DELIVERY),
    step(Stage::NocCheck, Stage::Live, "Accept, link is live", false, links::ACCEPT),
    step(Stage::NocCheck, Stage::Installation, "Details missing, send back", true, links::ACCEPT),
    step(Stage::NocCheck, Stage::Feasibility, "ISP not suitable", true, links::ACCEPT),
    step(Stage::Live, Stage::Installation, "Reconfigure", true, links::EDIT),
    step(Stage::Live, Stage::Blocked, "Block", true, links::EDIT),
    step(Stage::Live, Stage::Terminated, "Terminate", true, links::EDIT),
    step(Stage::Blocked, Stage::Live, "Unblock", false, links::EDIT),
    step(Stage::Blocked, Stage::Terminated, "Terminate", true, links::EDIT),
    step(Stage::NotFeasible, Stage::Feasibility, "Check again", false, links::EDIT),
    step(Stage::Terminated, Stage::Feasibility, "Start again", true, links::EDIT),
];

/// The steps a link can take from a stage.
pub fn moves_from(stage: Stage) -> impl Iterator<Item = &'static StageMove> {
    MOVES.iter().filter(move |step| step.from == stage)
}

/// A request to move a link.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct StageChange {
    /// Stage the person saw. Stops two people from moving a link at once.
    pub from: Stage,
    /// Stage to move to.
    pub to: Stage,
    /// Why, or anything worth remembering.
    pub note: Option<String>,
    /// The day it happened. Defaults to today.
    pub happened_on: Option<NaiveDate>,
}

impl StageChange {
    /// Cleans the input and finds the step it asks for.
    ///
    /// `current` is the link's stage now and `today` the latest allowed day.
    pub fn checked(
        self,
        current: Stage,
        today: NaiveDate,
    ) -> Result<(Self, &'static StageMove), DomainError> {
        if self.from != current {
            return Err(DomainError::Conflict(
                "Someone else has moved this link. Reload the page to see where it stands."
                    .to_owned(),
            ));
        }
        let step = moves_from(current)
            .find(|step| step.to == self.to)
            .ok_or_else(|| {
                DomainError::Conflict("The link cannot move to this stage from here.".to_owned())
            })?;
        let note = tidy(self.note);
        if step.needs_note && note.is_none() {
            return Err(DomainError::field("note", "Please give a reason."));
        }
        if note
            .as_ref()
            .is_some_and(|note| note.chars().count() > 1000)
        {
            return Err(DomainError::field("note", "Use 1000 characters or fewer."));
        }
        if self.happened_on.is_some_and(|day| day > today) {
            return Err(DomainError::field(
                "happened_on",
                "This day is in the future.",
            ));
        }
        Ok((Self { note, ..self }, step))
    }
}

/// One step that a link took.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StageEvent {
    /// Stage before. Empty for the first event.
    pub from_stage: Option<Stage>,
    /// Stage after.
    pub to_stage: Stage,
    /// Why, or anything worth remembering. Never shown to customers.
    pub note: Option<String>,
    /// The day it happened.
    pub happened_on: NaiveDate,
    /// Who entered it. Empty if their account is gone, and for customers.
    pub actor_name: Option<String>,
    /// When it was entered.
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(from: Stage, to: Stage, note: Option<&str>) -> StageChange {
        StageChange {
            from,
            to,
            note: note.map(ToOwned::to_owned),
            happened_on: None,
        }
    }

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
    }

    #[test]
    fn a_link_can_go_from_request_to_termination() {
        let path = [
            Stage::Requested,
            Stage::Feasibility,
            Stage::Ordered,
            Stage::Installation,
            Stage::NocCheck,
            Stage::Live,
            Stage::Terminated,
        ];
        for pair in path.windows(2) {
            let result = change(pair[0], pair[1], Some("why")).checked(pair[0], today());
            assert!(result.is_ok(), "{pair:?}");
        }
    }

    #[test]
    fn stages_cannot_be_skipped() {
        let skipped = change(Stage::Requested, Stage::Live, None);
        assert!(skipped.checked(Stage::Requested, today()).is_err());
    }

    #[test]
    fn every_stage_has_a_way_on() {
        for stage in Stage::ALL {
            assert!(moves_from(stage).next().is_some(), "{stage:?}");
        }
    }

    #[test]
    fn steps_back_need_a_reason() {
        let silent = change(Stage::Installation, Stage::Feasibility, Some("  "));
        assert!(silent.checked(Stage::Installation, today()).is_err());
    }

    #[test]
    fn notices_that_someone_else_was_faster() {
        let late = change(Stage::Requested, Stage::Feasibility, None);
        assert!(matches!(
            late.checked(Stage::Feasibility, today()),
            Err(DomainError::Conflict(_))
        ));
    }
}
