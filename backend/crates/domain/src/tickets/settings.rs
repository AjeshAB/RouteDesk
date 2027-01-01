//! Settings that apply to every ticket.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StatusGroup, TicketStatus, TicketType};
use crate::{
    links::Stage,
    shared::{DomainError, Validator},
};

/// Settings that apply to every ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TicketSettings {
    /// Id of the settings, for the change log.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketSettingsInput,
}

/// The team that takes over when a link reaches a stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct StageTeam {
    /// The stage.
    pub stage: Stage,
    /// The team.
    pub team_id: Uuid,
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
    /// Days during which a reply of the customer opens a closed ticket again.
    pub reopen_days: i32,
    /// The type of the ticket that comes with a new link. Empty for no ticket.
    pub connection_type_id: Option<Uuid>,
    /// The type of the ticket that monitoring raises for a link that is down.
    /// Empty for no ticket.
    #[serde(default)]
    pub link_down_type_id: Option<Uuid>,
    /// Minutes that a link is down before it gets a ticket.
    #[serde(default)]
    pub link_down_minutes: i32,
    /// The type of the ticket for an ISP payment that falls due. Empty for no
    /// ticket.
    #[serde(default)]
    pub payment_type_id: Option<Uuid>,
    /// How many days before it is due that ticket is raised.
    #[serde(default)]
    pub payment_days: i32,
    /// Share of a time target after which a ticket counts as due soon, in percent.
    pub warn_percent: i32,
    /// Who takes over at which stage of a link. At the others, the ticket stays
    /// with its team.
    #[serde(default)]
    pub stage_teams: Vec<StageTeam>,
}

impl TicketSettingsInput {
    /// The team that takes over at a stage.
    pub fn team_at(&self, stage: Stage) -> Option<Uuid> {
        let found = self.stage_teams.iter().find(|item| item.stage == stage);
        found.map(|item| item.team_id)
    }

    /// Cleans and checks the input against every status and type there is.
    pub fn checked(
        self,
        statuses: &[TicketStatus],
        types: &[TicketType],
    ) -> Result<Self, DomainError> {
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
            .check(
                "reopen_days",
                (0..=365).contains(&input.reopen_days),
                "Enter a number of days up to 365.",
            )
            .check(
                "connection_type_id",
                input
                    .connection_type_id
                    .is_none_or(|id| types.iter().any(|item| item.id == id)),
                "Choose one of the options.",
            )
            .check(
                "link_down_type_id",
                input
                    .link_down_type_id
                    .is_none_or(|id| types.iter().any(|item| item.id == id)),
                "Choose one of the options.",
            )
            .check(
                "link_down_minutes",
                (0..=1440).contains(&input.link_down_minutes),
                "Enter a number of minutes up to 1440.",
            )
            .check(
                "payment_type_id",
                input
                    .payment_type_id
                    .is_none_or(|id| types.iter().any(|item| item.id == id)),
                "Choose one of the options.",
            )
            .check(
                "payment_days",
                (0..=60).contains(&input.payment_days),
                "Enter a number of days up to 60.",
            )
            .check(
                "warn_percent",
                (10..=99).contains(&input.warn_percent),
                "Enter a number from 10 to 99.",
            )
            .check(
                "stage_teams",
                input.stage_teams.iter().enumerate().all(|(index, item)| {
                    let earlier = &input.stage_teams[..index];
                    earlier.iter().all(|other| other.stage != item.stage)
                }),
                "Choose one team for each stage.",
            )
            .finish()?;
        Ok(input)
    }
}
