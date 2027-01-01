//! A team and its members.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StaffAbsence, TeamPosition, TeamSharing};
use crate::shared::{DomainError, Validator, tidy_required};

/// A group of staff who share a kind of work.
///
/// Being in a team gives a person the role of their position for as long as they
/// are in it, next to the roles they were given directly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Team {
    /// Team id.
    pub id: Uuid,
    /// Unique name.
    pub name: String,
    /// What the team works on.
    pub description: String,
    /// Role that leads get. Empty if the team gives them none.
    pub lead_role_id: Option<Uuid>,
    /// Its name.
    pub lead_role_name: Option<String>,
    /// Role that employees get. Empty if the team gives them none.
    pub employee_role_id: Option<Uuid>,
    /// Its name.
    pub employee_role_name: Option<String>,
    /// Whether the team is in use.
    pub is_active: bool,
    /// How it shares out new tickets.
    #[serde(flatten)]
    pub sharing: TeamSharing,
    /// How many people are in it.
    pub member_count: i64,
}

impl Team {
    /// The role that a position gives.
    pub fn role_of(&self, position: TeamPosition) -> Option<Uuid> {
        match position {
            TeamPosition::Lead => self.lead_role_id,
            TeamPosition::Employee => self.employee_role_id,
        }
    }

    /// The roles of both positions, as far as they are set.
    pub fn role_ids(&self) -> Vec<Uuid> {
        [self.lead_role_id, self.employee_role_id]
            .into_iter()
            .flatten()
            .collect()
    }
}

/// Details of a new or changed team.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct TeamInput {
    /// Unique name.
    pub name: String,
    /// What the team works on. May be empty.
    pub description: String,
    /// Role that leads get. Empty for none.
    pub lead_role_id: Option<Uuid>,
    /// Role that employees get. Empty for none.
    pub employee_role_id: Option<Uuid>,
    /// Whether the team is in use.
    pub is_active: bool,
    /// How it shares out new tickets.
    #[serde(flatten)]
    pub sharing: TeamSharing,
}

impl TeamInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            description: tidy_required(&self.description),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 60)
            .check(
                "description",
                input.description.chars().count() <= 200,
                "Use 200 characters or fewer.",
            )
            .finish()?;
        Ok(input)
    }
}

/// A person in a team.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TeamMember {
    /// User id.
    pub user_id: Uuid,
    /// Their name.
    pub full_name: String,
    /// Their email address.
    pub email: String,
    /// Whether they can log in.
    pub is_active: bool,
    /// What they are in the team.
    pub position: TeamPosition,
    /// Whether they are away.
    pub absence: StaffAbsence,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_team_needs_only_a_name() {
        let input = |name: &str| TeamInput {
            name: name.to_owned(),
            description: String::new(),
            lead_role_id: None,
            employee_role_id: None,
            is_active: true,
            sharing: TeamSharing::default(),
        };
        assert_eq!(
            input(" Network Warriors ").checked().unwrap().name,
            "Network Warriors"
        );
        assert!(input("  ").checked().is_err());
    }
}
