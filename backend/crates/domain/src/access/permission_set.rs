//! A set of permissions, as held by a role or a person.

use std::collections::BTreeSet;

use super::{Permission, Portal, catalogue};
use crate::shared::DomainError;

/// Permissions without duplicates, in a stable order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionSet(BTreeSet<Permission>);

impl PermissionSet {
    /// Every permission in the catalogue, including ones added in later releases.
    pub fn all() -> Self {
        catalogue::actions()
            .map(|action| action.permission)
            .collect()
    }

    /// Builds the set for a role from the keys a user picked.
    ///
    /// Refuses unknown keys and keys that do not apply to the role's portal.
    /// Adds a module's "view" permission whenever another of its actions is
    /// picked, because nobody can edit what they cannot open.
    pub fn for_role(keys: &[String], portal: Portal) -> Result<Self, DomainError> {
        let mut set = BTreeSet::new();
        for key in keys {
            let (module, action) = catalogue::find_action(key).ok_or_else(|| {
                DomainError::field("permissions", format!("Unknown permission: {key}"))
            })?;
            if !action.audience.includes(portal) {
                return Err(DomainError::field(
                    "permissions",
                    format!(
                        "\"{}: {}\" is not available in this portal.",
                        module.label, action.label
                    ),
                ));
            }
            set.insert(action.permission);
            set.insert(module.view_permission());
        }
        Ok(Self(set))
    }

    /// Builds a set from stored keys, skipping any that no longer exist.
    ///
    /// Skipping is the safe direction: a permission that was removed from the
    /// product grants nothing.
    pub fn from_stored<S: AsRef<str>>(keys: &[S]) -> Self {
        keys.iter()
            .filter_map(|key| Permission::find(key.as_ref()))
            .collect()
    }

    /// Whether the set holds a permission.
    pub fn contains(&self, permission: Permission) -> bool {
        self.0.contains(&permission)
    }

    /// The permissions in this set that staff access depends on and `other` lacks.
    ///
    /// Customer-only permissions are left out. They only ever reach a customer's
    /// own records, so granting them gives nobody extra power over the system.
    pub fn staff_permissions_missing_from(&self, other: &Self) -> Vec<Permission> {
        self.0
            .difference(&other.0)
            .copied()
            .filter(|permission| {
                catalogue::find_action(permission.key())
                    .is_some_and(|(_, action)| action.audience.includes(Portal::Operations))
            })
            .collect()
    }

    /// The permissions, in order.
    pub fn iter(&self) -> impl Iterator<Item = Permission> + '_ {
        self.0.iter().copied()
    }

    /// The stored keys, in order.
    pub fn keys(&self) -> Vec<String> {
        self.iter().map(|item| item.key().to_owned()).collect()
    }
}

impl FromIterator<Permission> for PermissionSet {
    fn from_iter<I: IntoIterator<Item = Permission>>(permissions: I) -> Self {
        Self(permissions.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::catalogue::{customer_invoices, users};

    fn keys(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn adds_view_when_another_action_is_picked() {
        let set = PermissionSet::for_role(&keys(&["users.edit"]), Portal::Operations).unwrap();
        assert!(set.contains(users::VIEW) && set.contains(users::EDIT));
    }

    #[test]
    fn refuses_unknown_permissions() {
        assert!(PermissionSet::for_role(&keys(&["users.fly"]), Portal::Operations).is_err());
    }

    #[test]
    fn refuses_staff_permissions_on_a_customer_role() {
        assert!(PermissionSet::for_role(&keys(&["users.view"]), Portal::Customer).is_err());
    }

    #[test]
    fn customer_only_permissions_do_not_count_as_staff_power() {
        let set: PermissionSet = [customer_invoices::PAY, users::VIEW].into_iter().collect();
        assert_eq!(
            set.staff_permissions_missing_from(&PermissionSet::default()),
            vec![users::VIEW]
        );
    }

    #[test]
    fn stored_keys_that_no_longer_exist_grant_nothing() {
        let set = PermissionSet::from_stored(&["users.view", "retired.view"]);
        assert_eq!(set.keys(), vec!["users.view"]);
    }
}
