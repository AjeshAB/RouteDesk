//! One line in the change log.

use uuid::Uuid;

use super::Changes;

/// Kind of record that changed.
#[derive(Debug, Clone, Copy)]
pub enum EntityType {
    /// A user.
    User,
    /// A role.
    Role,
    /// A role set.
    RoleSet,
    /// A login on a device.
    Session,
}

impl EntityType {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Role => "role",
            Self::RoleSet => "role_set",
            Self::Session => "session",
        }
    }
}

/// What happened to it.
#[derive(Debug, Clone, Copy)]
pub enum ChangeAction {
    /// It was added.
    Created,
    /// Its fields changed.
    Updated,
    /// It was removed.
    Deleted,
    /// Its password was changed or reset.
    PasswordChanged,
    /// The login was ended by an administrator.
    Revoked,
}

impl ChangeAction {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Deleted => "deleted",
            Self::PasswordChanged => "password_changed",
            Self::Revoked => "revoked",
        }
    }
}

/// One line in the change log.
#[derive(Debug)]
pub struct ChangeEntry {
    /// Who did it. Empty for command line tools.
    pub actor_id: Option<Uuid>,
    /// Kind of record.
    pub entity_type: EntityType,
    /// Which record.
    pub entity_id: Uuid,
    /// What happened.
    pub action: ChangeAction,
    /// Field differences, where they apply.
    pub changes: Changes,
}
