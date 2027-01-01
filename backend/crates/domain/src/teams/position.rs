//! What a person is in a team.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::stored_enum;

stored_enum! {
    /// What a person is in a team. Each position comes with a role.
    pub enum TeamPosition {
        /// Leads the team.
        Lead = "lead",
        /// Works in the team.
        Employee = "employee",
    }
}

/// A team that a person is in, and as what.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TeamPlace {
    /// Team id.
    pub team_id: Uuid,
    /// What the person is there.
    pub position: TeamPosition,
}
