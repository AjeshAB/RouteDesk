//! A single permission, such as `users.edit`.

use serde::{Serialize, Serializer};

use super::catalogue;

/// A permission that exists in the catalogue.
///
/// The only ways to get one are the constants in the catalogue's module files
/// and [`Permission::find`], so a mistyped permission cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Permission(&'static str);

impl Permission {
    /// Defines a permission. Only the catalogue may do this.
    pub(super) const fn define(key: &'static str) -> Self {
        Self(key)
    }

    /// The stored form, `module.action`.
    pub fn key(self) -> &'static str {
        self.0
    }

    /// Looks up a stored key. Returns `None` if no module defines it.
    pub fn find(key: &str) -> Option<Self> {
        catalogue::actions()
            .map(|action| action.permission)
            .find(|permission| permission.0 == key)
    }
}

impl Serialize for Permission {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0)
    }
}
