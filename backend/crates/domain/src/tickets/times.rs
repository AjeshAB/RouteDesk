//! The time targets of a ticket, as people see them.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::shared::stored_enum;

stored_enum! {
    /// How a ticket stands with the next time that somebody waits for.
    pub enum TimeState {
        /// There is time.
        OnTime = "on_time",
        /// Most of the time is used up.
        Soon = "soon",
        /// The time is over.
        Late = "late",
    }
}

impl TimeState {
    /// Its name on screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::OnTime => "On time",
            Self::Soon => "Due soon",
            Self::Late => "Late",
        }
    }
}

/// When things have to be done, and when they were.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketTimes {
    /// How the ticket stands. Empty without a target, and while it is paused or
    /// done.
    pub state: Option<TimeState>,
    /// The next time that somebody waits for. Empty like the state.
    pub next_due_at: Option<DateTime<Utc>>,
    /// By when the customer should have a first reply.
    pub first_reply_due_at: Option<DateTime<Utc>>,
    /// When staff first replied.
    pub first_replied_at: Option<DateTime<Utc>>,
    /// By when the work should be done.
    pub resolution_due_at: Option<DateTime<Utc>>,
}
