//! Silence during planned work.

use chrono::{DateTime, Days, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::AlertOwner;
use crate::shared::{DomainError, Validator, tidy};

/// A time in which nobody is told about a record. What is still true afterwards
/// is sent when it ends.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AlertPause {
    /// Pause id.
    pub id: Uuid,
    /// What it applies to.
    pub owner: AlertOwner,
    /// When it ends by itself.
    pub ends_at: DateTime<Utc>,
    /// Why.
    pub reason: Option<String>,
    /// Who started it. Empty if their account is gone.
    pub actor_name: Option<String>,
}

/// What a person enters to start one.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AlertPauseInput {
    /// When it ends by itself.
    pub ends_at: DateTime<Utc>,
    /// Why.
    pub reason: Option<String>,
}

impl AlertPauseInput {
    /// Cleans and checks the input. A pause always ends, because a forgotten one
    /// would hide real trouble.
    pub fn checked(self, now: DateTime<Utc>) -> Result<Self, DomainError> {
        let input = Self {
            reason: tidy(self.reason),
            ..self
        };
        let latest = now.checked_add_days(Days::new(90)).unwrap_or(now);
        Validator::default()
            .check(
                "ends_at",
                input.ends_at > now && input.ends_at <= latest,
                "Choose a time within the next 90 days.",
            )
            .optional_text("reason", input.reason.as_ref(), 300)
            .finish()?;
        Ok(input)
    }
}
