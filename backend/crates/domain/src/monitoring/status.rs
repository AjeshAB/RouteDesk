//! What a check found, and what that says about a link.

use crate::shared::stored_enum;

stored_enum! {
    /// Result of one check.
    pub enum CheckResult {
        /// Answered within the limits.
        Good = "good",
        /// Answered, but slowly or with losses.
        Bad = "bad",
        /// No ping was answered.
        Failed = "failed",
    }
}

stored_enum! {
    /// Where a monitored link stands.
    pub enum LinkStatus {
        /// Works.
        Up = "up",
        /// Works, but badly. Also called congested.
        Weak = "weak",
        /// Does not answer.
        Down = "down",
    }
}

stored_enum! {
    /// Status of any link, as lists show it.
    pub enum MonitoringStatus {
        /// Does not answer.
        Down = "down",
        /// Works, but badly.
        Weak = "weak",
        /// Works.
        Up = "up",
        /// Will be checked, but was not yet.
        Waiting = "waiting",
        /// Is not checked: not live, switched off, or without a static IP.
        Unmonitored = "unmonitored",
    }
}
