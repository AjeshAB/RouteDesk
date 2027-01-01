//! What the create and update endpoints accept.

use domain::{roles::RoleSetInput, shared::DomainError};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Details of a role set.
#[derive(Deserialize, ToSchema)]
pub struct RoleSetRequest {
    /// Unique name.
    name: String,
    /// What the set is for. May be empty.
    description: String,
    /// Roles in the set. All must belong to the same portal.
    role_ids: Vec<Uuid>,
}

impl TryFrom<RoleSetRequest> for RoleSetInput {
    type Error = DomainError;

    fn try_from(body: RoleSetRequest) -> Result<Self, Self::Error> {
        Self::new(&body.name, &body.description, body.role_ids)
    }
}
