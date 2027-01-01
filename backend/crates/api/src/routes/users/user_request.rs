//! What the create and update endpoints accept.

use domain::{shared::DomainError, users::UserInput};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Details of a user.
#[derive(Deserialize, ToSchema)]
pub struct UserRequest {
    /// Login name.
    email: String,
    /// Name shown in the product.
    full_name: String,
    /// Whether the person can log in.
    is_active: bool,
    /// Roles to hold. All must belong to the same portal.
    role_ids: Vec<Uuid>,
    /// Projects a customer can see. Leave empty for staff.
    #[serde(default)]
    project_ids: Vec<Uuid>,
}

impl TryFrom<UserRequest> for UserInput {
    type Error = DomainError;

    fn try_from(body: UserRequest) -> Result<Self, Self::Error> {
        Self::new(
            &body.email,
            &body.full_name,
            body.is_active,
            body.role_ids,
            body.project_ids,
        )
    }
}
