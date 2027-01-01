//! Ticket records.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{StatusGroup, TicketColour, TicketIcon, TicketTimes};
use crate::links::Stage;
use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator, tidy, tidy_required},
};

/// Someone who works on a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketPerson {
    /// User id.
    pub id: Uuid,
    /// Their name.
    pub full_name: String,
}

/// One piece of work that somebody asked for.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Ticket {
    /// Ticket id.
    pub id: Uuid,
    /// Readable code, such as TKT-1042.
    pub code: String,
    /// What it is about, in one line.
    pub subject: String,
    /// The whole story.
    pub description: Option<String>,
    /// Kind of work.
    pub type_id: Uuid,
    /// Name of that kind.
    pub type_name: String,
    /// Picture of that kind.
    pub type_icon: TicketIcon,
    /// Where it stands.
    pub status_id: Uuid,
    /// Name of that status.
    pub status_name: String,
    /// Colour of that status.
    pub status_colour: TicketColour,
    /// What that status means.
    pub status_group: StatusGroup,
    /// How urgent it is.
    pub priority_id: Uuid,
    /// Name of that priority.
    pub priority_name: String,
    /// Colour of that priority.
    pub priority_colour: TicketColour,
    /// The team that works on it.
    pub team_id: Option<Uuid>,
    /// Name of that team.
    pub team_name: Option<String>,
    /// The customer it is for.
    pub project_id: Option<Uuid>,
    /// Name of that project.
    pub project_name: Option<String>,
    /// The location it is about.
    pub location_id: Option<Uuid>,
    /// Name of that location.
    pub location_name: Option<String>,
    /// The link it is about.
    pub link_id: Option<Uuid>,
    /// Code of that link.
    pub link_code: Option<String>,
    /// Circuit number of that link.
    pub link_circuit: Option<String>,
    /// Provider of that link.
    pub isp_name: Option<String>,
    /// Whether its location has another link that works. Empty without a location.
    pub other_link_works: Option<bool>,
    /// Where that link stands.
    pub link_stage: Option<Stage>,
    /// Whether the stages of that link decide the team and the end of the ticket.
    pub follows_link: bool,
    /// Whether the customer sees it and its replies.
    pub is_for_customer: bool,
    /// Whether the customer wrote last and waits for an answer.
    pub awaits_reply: bool,
    /// Who gets the emails about it.
    pub email_addresses: Vec<String>,
    /// Whether replies are emailed: there is somebody to email, and that kind of
    /// email is switched on.
    pub emails_replies: bool,
    /// Who works on it.
    pub assignees: Vec<TicketPerson>,
    /// Who follows it without working on it.
    pub followers: Vec<TicketPerson>,
    /// Free labels.
    pub tags: Vec<String>,
    /// Optional details.
    pub details: Details,
    /// The ticket that goes on in place of this one, if it was merged.
    pub merged_into_id: Option<Uuid>,
    /// Code of that ticket.
    pub merged_into_code: Option<String>,
    /// Who raised it. Empty if their account is gone.
    pub created_by_name: Option<String>,
    /// Name and address of whoever raised it by email.
    pub sender: Option<String>,
    /// When it was raised.
    pub created_at: DateTime<Utc>,
    /// When it last changed or got a note.
    pub updated_at: DateTime<Utc>,
    /// When it was done. Empty while it is not.
    pub resolved_at: Option<DateTime<Utc>>,
    /// When things have to be done.
    pub times: TicketTimes,
}

impl Ticket {
    /// Whether a reply would reach anybody, in the customer portal or by email.
    pub fn can_be_answered(&self) -> bool {
        self.is_for_customer || self.emails_replies
    }

    /// What a person would enter to keep the ticket as it is.
    pub fn to_input(&self) -> TicketInput {
        TicketInput {
            subject: self.subject.clone(),
            description: self.description.clone(),
            type_id: self.type_id,
            priority_id: self.priority_id,
            team_id: self.team_id,
            project_id: self.project_id,
            location_id: self.location_id,
            link_id: self.link_id,
            is_for_customer: self.is_for_customer,
            details: self.details.clone(),
        }
    }
}

/// What a person enters for a ticket. Its status and people have requests of
/// their own.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TicketInput {
    /// What it is about, in one line.
    pub subject: String,
    /// The whole story.
    pub description: Option<String>,
    /// Kind of work.
    pub type_id: Uuid,
    /// How urgent it is.
    pub priority_id: Uuid,
    /// The team that works on it.
    pub team_id: Option<Uuid>,
    /// The customer it is for. Follows from the location if there is one.
    pub project_id: Option<Uuid>,
    /// The location it is about. Follows from the link if there is one.
    pub location_id: Option<Uuid>,
    /// The link it is about.
    pub link_id: Option<Uuid>,
    /// Whether the customer sees it and its replies. Needs a project.
    #[serde(default)]
    pub is_for_customer: bool,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl TicketInput {
    /// Cleans and checks the input. `fields` are those that the type asks for.
    pub fn checked(self, fields: &RecordFields) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let input = Self {
            subject: tidy_required(&self.subject),
            description: tidy(self.description),
            details: self.details.checked(fields, &mut validator)?,
            ..self
        };
        validator
            .text("subject", &input.subject, 200)
            .optional_text("description", input.description.as_ref(), 10_000)
            .finish()?;
        Ok(input)
    }
}
