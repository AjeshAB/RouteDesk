//! Logins that belong to a link, such as its Wi-Fi networks and its router.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    access::{Permission, catalogue::links},
    shared::{DomainError, Validator, tidy, tidy_required},
};

/// What a login is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    /// A Wi-Fi network.
    Wifi,
    /// The router's or modem's admin page.
    Router,
    /// The ISP's customer website.
    IspPortal,
    /// The connection itself, such as PPPoE.
    Connection,
    /// Anything else.
    Other,
}

impl CredentialKind {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wifi => "wifi",
            Self::Router => "router",
            Self::IspPortal => "isp_portal",
            Self::Connection => "connection",
            Self::Other => "other",
        }
    }

    /// The permission needed to see its password. Wi-Fi has its own, so that
    /// someone can read it out without getting into the router.
    pub fn reveal_permission(self) -> Permission {
        match self {
            Self::Wifi => links::REVEAL_WIFI_PASSWORDS,
            _ => links::REVEAL_PASSWORDS,
        }
    }
}

impl FromStr for CredentialKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        [
            Self::Wifi,
            Self::Router,
            Self::IspPortal,
            Self::Connection,
            Self::Other,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == value)
        .ok_or_else(|| format!("unknown kind of login {value:?}"))
    }
}

/// A login, without its password.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Credential {
    /// Login id.
    pub id: Uuid,
    /// The link it belongs to.
    pub link_id: Uuid,
    /// What it is for.
    pub kind: CredentialKind,
    /// Network name, or a name for the login.
    pub name: String,
    /// Where to log in.
    pub address: Option<String>,
    /// Username.
    pub username: Option<String>,
    /// Anything else, such as the band or who may use it.
    pub notes: Option<String>,
    /// Whether a password is stored.
    pub has_password: bool,
    /// When the password was last changed.
    pub password_changed_at: Option<DateTime<Utc>>,
}

/// What to do with the stored password.
#[derive(Clone, PartialEq, Eq)]
pub enum PasswordChange {
    /// Leave it as it is.
    Keep,
    /// Forget it.
    Remove,
    /// Store this one.
    Replace(String),
}

/// What a person enters for a login.
#[derive(Clone, Deserialize, ToSchema)]
pub struct CredentialInput {
    /// What it is for.
    pub kind: CredentialKind,
    /// Network name, or a name for the login.
    pub name: String,
    /// Where to log in.
    pub address: Option<String>,
    /// Username.
    pub username: Option<String>,
    /// Anything else.
    pub notes: Option<String>,
    /// New password. Leave it out to keep the stored one, and send an empty text
    /// to remove it.
    pub password: Option<String>,
}

/// Leaves the password out, so that it cannot reach a log by accident.
impl fmt::Debug for CredentialInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CredentialInput")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl CredentialInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            address: tidy(self.address),
            username: tidy(self.username),
            notes: tidy(self.notes),
            // Spaces can be part of a password, so it is stored as typed.
            ..self
        };
        Validator::default()
            .text("name", &input.name, 120)
            .optional_text("address", input.address.as_ref(), 300)
            .optional_text("username", input.username.as_ref(), 200)
            .optional_text("notes", input.notes.as_ref(), 1000)
            .optional_text("password", input.password.as_ref(), 300)
            .finish()?;
        Ok(input)
    }

    /// What to do with the stored password.
    pub fn password_change(&self) -> PasswordChange {
        match self.password.as_deref() {
            None => PasswordChange::Keep,
            Some("") => PasswordChange::Remove,
            Some(password) => PasswordChange::Replace(password.to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_never_shows_the_password() {
        let input = CredentialInput {
            kind: CredentialKind::Wifi,
            name: "Office".to_owned(),
            address: None,
            username: None,
            notes: None,
            password: Some("hunter2".to_owned()),
        };
        assert!(!format!("{input:?}").contains("hunter2"));
    }

    #[test]
    fn wifi_has_its_own_permission() {
        assert_ne!(
            CredentialKind::Wifi.reveal_permission(),
            CredentialKind::Router.reveal_permission()
        );
    }
}
