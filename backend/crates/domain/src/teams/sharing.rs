//! Who gets the new tickets of a team.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::stored_enum;

stored_enum! {
    /// How new tickets find somebody.
    pub enum TicketSharing {
        /// They wait until somebody takes or assigns them.
        ByHand = "by_hand",
        /// They go to the person whose last one is the longest ago.
        InTurn = "in_turn",
        /// They go to the person with the fewest open tickets.
        FewestOpen = "fewest_open",
    }
}

/// How a team shares out its tickets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct TeamSharing {
    /// How new tickets find somebody.
    pub sharing: TicketSharing,
    /// Whether leads get tickets like everyone else.
    pub shares_with_leads: bool,
    /// Whether people who are away are left out.
    pub skips_away: bool,
}

impl Default for TeamSharing {
    fn default() -> Self {
        Self {
            sharing: TicketSharing::ByHand,
            shares_with_leads: false,
            skips_away: true,
        }
    }
}
