//! A named bundle of roles.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    shared::{DomainError, Validator},
    users::RoleSummary,
};

/// A bundle of roles that can be applied to a user in one step.
///
/// Applying a set copies its roles to the user. Changing the set later does not
/// change people who already have those roles.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RoleSet {
    /// Role set id.
    pub id: Uuid,
    /// Unique name.
    pub name: String,
    /// What the set is for.
    pub description: String,
    /// The roles in it, by name.
    pub roles: Vec<RoleSummary>,
}

/// Details for a new or changed role set, cleaned and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleSetInput {
    /// Unique name.
    pub name: String,
    /// What the set is for. May be empty.
    pub description: String,
    /// Roles in the set, without duplicates.
    pub role_ids: Vec<Uuid>,
}

impl RoleSetInput {
    /// Cleans and checks raw input.
    pub fn new(
        name: &str,
        description: &str,
        mut role_ids: Vec<Uuid>,
    ) -> Result<Self, DomainError> {
        role_ids.sort_unstable();
        role_ids.dedup();
        Validator::default()
            .text("name", name, 60)
            .check(
                "description",
                description.trim().chars().count() <= 200,
                "Use 200 characters or fewer.",
            )
            .check(
                "role_ids",
                !role_ids.is_empty(),
                "Choose at least one role.",
            )
            .finish()?;

        Ok(Self {
            name: name.trim().to_owned(),
            description: description.trim().to_owned(),
            role_ids,
        })
    }
}
