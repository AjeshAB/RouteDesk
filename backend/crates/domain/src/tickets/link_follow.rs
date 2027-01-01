//! Tickets that follow a new link until it works.

use crate::links::Stage;

/// What a step of a link means for the ticket that follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowStep {
    /// The work goes on, maybe with another team.
    GoesOn,
    /// The work starts again after it had ended.
    StartsAgain,
    /// There is nothing left to do.
    Ends,
    /// It has nothing to do with the installation.
    Ignored,
}

impl FollowStep {
    /// Works out what a step means.
    pub fn of(from: Stage, to: Stage) -> Self {
        let is_work = |stage: Stage| stage != Stage::Live && stage.step_to_live().is_some();
        match (is_work(from), is_work(to)) {
            (true, true) => Self::GoesOn,
            (false, true) => Self::StartsAgain,
            (true, false) => Self::Ends,
            (false, false) => Self::Ignored,
        }
    }
}

/// Whether a link at this stage still has to be connected.
pub fn can_follow(stage: Stage) -> bool {
    FollowStep::of(stage, Stage::Live) == FollowStep::Ends
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_ends_and_starts_again_with_its_link() {
        for (from, to, expected) in [
            (Stage::Requested, Stage::Feasibility, FollowStep::GoesOn),
            (Stage::NocCheck, Stage::Installation, FollowStep::GoesOn),
            (Stage::NocCheck, Stage::Live, FollowStep::Ends),
            (Stage::Feasibility, Stage::NotFeasible, FollowStep::Ends),
            (
                Stage::NotFeasible,
                Stage::Feasibility,
                FollowStep::StartsAgain,
            ),
            (Stage::Live, Stage::Installation, FollowStep::StartsAgain),
            (Stage::Live, Stage::Blocked, FollowStep::Ignored),
            (Stage::Blocked, Stage::Terminated, FollowStep::Ignored),
        ] {
            assert_eq!(FollowStep::of(from, to), expected, "{from:?} to {to:?}");
        }
        assert!(can_follow(Stage::Requested));
        assert!(!can_follow(Stage::Live));
    }
}
