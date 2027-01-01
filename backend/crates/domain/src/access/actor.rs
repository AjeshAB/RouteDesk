//! The signed-in person a request is made for.

use uuid::Uuid;

use super::{Permission, PermissionSet, Portal};
use crate::shared::DomainError;

/// A signed-in person and everything they may do.
///
/// Built afresh for every request, so a changed role or a deactivated account
/// takes effect at once.
#[derive(Debug, Clone)]
pub struct Actor {
    /// The person's user id.
    pub user_id: Uuid,
    /// The portal their roles belong to.
    pub portal: Portal,
    /// Whether they hold the protected Admin role.
    pub is_admin: bool,
    /// The combined permissions of all their roles.
    pub permissions: PermissionSet,
}

impl Actor {
    /// Stops with an error unless the person holds `permission`.
    pub fn require(&self, permission: Permission) -> Result<(), DomainError> {
        if self.permissions.contains(permission) {
            Ok(())
        } else {
            Err(DomainError::Forbidden(
                "You do not have permission to do this.".to_owned(),
            ))
        }
    }

    /// Stops with an error unless the person holds at least one of `permissions`.
    pub fn require_any(&self, permissions: &[Permission]) -> Result<(), DomainError> {
        if permissions
            .iter()
            .any(|permission| self.permissions.contains(*permission))
        {
            Ok(())
        } else {
            Err(DomainError::Forbidden(
                "You do not have permission to do this.".to_owned(),
            ))
        }
    }

    /// The user id to limit records to, or `None` for staff, who see all of them.
    ///
    /// Customers only ever see projects that are linked to their login. Every
    /// query that a customer can reach takes this value.
    pub fn limited_to(&self) -> Option<Uuid> {
        match self.portal {
            Portal::Customer => Some(self.user_id),
            Portal::Operations => None,
        }
    }

    /// Whether the person is a customer, who must not see internal notes.
    pub fn is_customer(&self) -> bool {
        self.portal == Portal::Customer
    }

    /// Stops with an error if the person is a customer, whatever their roles say.
    pub fn require_staff(&self) -> Result<(), DomainError> {
        if self.is_customer() {
            Err(DomainError::Forbidden(
                "You do not have permission to do this.".to_owned(),
            ))
        } else {
            Ok(())
        }
    }

    /// Stops with an error if `granted` holds anything this person lacks.
    ///
    /// Without this rule, someone who may only edit roles could give themselves
    /// every permission in the system.
    pub fn require_can_grant(&self, granted: &PermissionSet) -> Result<(), DomainError> {
        let missing = granted.staff_permissions_missing_from(&self.permissions);
        if missing.is_empty() {
            return Ok(());
        }
        let list: Vec<&str> = missing.iter().map(|permission| permission.key()).collect();
        Err(DomainError::Forbidden(format!(
            "You can only manage access that you have yourself. Missing: {}.",
            list.join(", ")
        )))
    }

    /// Stops with an error unless the person holds the protected Admin role.
    pub fn require_admin(&self) -> Result<(), DomainError> {
        if self.is_admin {
            Ok(())
        } else {
            Err(DomainError::Forbidden(
                "Only an Admin can manage Admin access.".to_owned(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::catalogue::{roles, users};

    fn actor(permissions: &[Permission]) -> Actor {
        Actor {
            user_id: Uuid::nil(),
            portal: Portal::Operations,
            is_admin: false,
            permissions: permissions.iter().copied().collect(),
        }
    }

    #[test]
    fn requires_the_exact_permission() {
        let person = actor(&[users::VIEW]);
        assert!(person.require(users::VIEW).is_ok());
        assert!(person.require(users::EDIT).is_err());
    }

    #[test]
    fn cannot_grant_more_than_they_hold() {
        let person = actor(&[roles::VIEW, roles::EDIT]);
        assert!(
            person
                .require_can_grant(&[roles::VIEW].into_iter().collect())
                .is_ok()
        );
        assert!(person.require_can_grant(&PermissionSet::all()).is_err());
    }
}
