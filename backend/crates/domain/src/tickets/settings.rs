//! Settings that apply to every ticket.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StatusGroup, TicketStatus};
use crate::shared::{DomainError, Validator};

/// Settings that apply to every ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketSettings {
    /// Id of the settings, for the change log.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketSettingsInput,
}

/// What an administrator can set for every ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketSettingsInput {
    /// What the codes of new tickets start with, such as `TKT`.
    pub code_prefix: String,
    /// The status of a new ticket.
    pub new_status_id: Uuid,
    /// The status of a ticket that is opened again.
    pub reopen_status_id: Uuid,
}

impl TicketSettingsInput {
    /// Cleans and checks the input against every status there is.
    pub fn checked(self, statuses: &[TicketStatus]) -> Result<Self, DomainError> {
        let input = Self {
            code_prefix: self.code_prefix.trim().to_uppercase(),
            ..self
        };
        let can_start = |id: Uuid| {
            statuses.iter().any(|status| {
                status.id == id && status.input.is_active && status.input.group == StatusGroup::Open
            })
        };
        let message = "Choose a status in use from the group Open.";
        Validator::default()
            .text("code_prefix", &input.code_prefix, 10)
            .check(
                "code_prefix",
                input
                    .code_prefix
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric()),
                "Use only letters and digits.",
            )
            .check("new_status_id", can_start(input.new_status_id), message)
            .check(
                "reopen_status_id",
                can_start(input.reopen_status_id),
                message,
            )
            .finish()?;
        Ok(input)
    }
}
