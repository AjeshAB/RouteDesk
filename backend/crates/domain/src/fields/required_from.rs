//! When a detail stops being optional.

use crate::{links::Stage, shared::stored_enum};

use super::RecordKind;

stored_enum! {
    /// From when a detail has to be filled in.
    pub enum RequiredFrom {
        /// Always: the record cannot be saved without it.
        Start = "start",
        /// Before a link's feasibility check starts.
        Feasibility = "feasibility",
        /// Before a link's order goes for approval.
        Ordered = "ordered",
        /// Before a link is installed.
        Installation = "installation",
        /// Before the network team checks a link.
        NocCheck = "noc_check",
        /// Before a link goes live.
        Live = "live",
    }
}

impl RequiredFrom {
    /// The stage that cannot be entered without the detail. `None` if it is
    /// needed from the start.
    fn stage(self) -> Option<Stage> {
        match self {
            Self::Start => None,
            Self::Feasibility => Some(Stage::Feasibility),
            Self::Ordered => Some(Stage::Ordered),
            Self::Installation => Some(Stage::Installation),
            Self::NocCheck => Some(Stage::NocCheck),
            Self::Live => Some(Stage::Live),
        }
    }

    /// Whether a link at this stage should have the detail.
    pub(super) fn is_due_at(self, stage: Stage) -> bool {
        let Some(from) = self.stage() else {
            return true;
        };
        // Blocked and ended links are off the path and are left alone.
        match (from.step_to_live(), stage.step_to_live()) {
            (Some(from), Some(now)) => now >= from,
            _ => false,
        }
    }

    /// Whether this kind of record can use it. Only links have stages.
    pub(super) fn fits(self, record: RecordKind) -> bool {
        self == Self::Start || record == RecordKind::Link
    }
}
