//! Which details each kind of record has: the single source of truth.
//!
//! To add a detail, add a line to the file of its record. To offer choices that
//! an administrator can extend, use a list instead (`domain::lists`). Passwords
//! never belong here: they are stored encrypted, as a link's logins.

mod billing_profile;
mod equipment;
mod isp;
mod link;
mod location;
mod project;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{Field, FieldGroup};

/// A kind of record that has optional details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    /// A customer.
    Project,
    /// Who invoices are addressed to.
    BillingProfile,
    /// A site.
    Location,
    /// An internet provider.
    Isp,
    /// An internet link.
    Link,
    /// A device on a link.
    Equipment,
}

impl RecordKind {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Project,
        Self::BillingProfile,
        Self::Location,
        Self::Isp,
        Self::Link,
        Self::Equipment,
    ];

    /// The groups of fields, in the order people see them.
    pub fn groups(self) -> &'static [FieldGroup] {
        match self {
            Self::Project => project::GROUPS,
            Self::BillingProfile => billing_profile::GROUPS,
            Self::Location => location::GROUPS,
            Self::Isp => isp::GROUPS,
            Self::Link => link::GROUPS,
            Self::Equipment => equipment::GROUPS,
        }
    }

    /// Finds a field by its stored name.
    pub fn field(self, key: &str) -> Option<&'static Field> {
        self.groups()
            .iter()
            .flat_map(|group| group.fields)
            .find(|field| field.key == key)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::fields::FieldType;

    #[test]
    fn keys_are_unique_within_a_record() {
        for kind in RecordKind::ALL {
            let mut seen = HashSet::new();
            for field in kind.groups().iter().flat_map(|group| group.fields) {
                assert!(seen.insert(field.key), "{kind:?}: {}", field.key);
                assert_eq!(
                    field.field_type == FieldType::Choice,
                    !field.options.is_empty(),
                    "{kind:?}: {}",
                    field.key
                );
            }
        }
    }

    #[test]
    fn no_field_invites_a_password() {
        for kind in RecordKind::ALL {
            for field in kind.groups().iter().flat_map(|group| group.fields) {
                assert!(!field.key.contains("password"), "{kind:?}: {}", field.key);
            }
        }
    }
}
