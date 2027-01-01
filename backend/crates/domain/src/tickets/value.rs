//! What a ticket has in a field, for files that people open elsewhere.

use chrono::{DateTime, NaiveDate, Utc};

use super::{Ticket, TicketField, TicketFieldSource, TicketPerson, TicketProperty};

/// One value of a ticket in the words that people see.
#[derive(Debug, Clone, PartialEq)]
pub enum TicketValue {
    /// Nothing.
    Empty,
    /// Words.
    Text(String),
    /// A number.
    Number(f64),
    /// A day.
    Day(NaiveDate),
    /// A moment.
    Moment(DateTime<Utc>),
}

impl TicketValue {
    fn text(text: impl Into<String>) -> Self {
        let text = text.into();
        if text.is_empty() {
            Self::Empty
        } else {
            Self::Text(text)
        }
    }

    fn yes_or_no(is_yes: bool) -> Self {
        Self::text(if is_yes { "Yes" } else { "No" })
    }

    fn people(people: &[TicketPerson]) -> Self {
        let names: Vec<_> = people.iter().map(|it| it.full_name.as_str()).collect();
        Self::text(names.join(", "))
    }

    /// Reads what a ticket has in a field.
    pub fn of(ticket: &Ticket, field: &TicketField) -> Self {
        let optional = |text: &Option<String>| Self::text(text.clone().unwrap_or_default());
        let property = match &field.source {
            TicketFieldSource::Detail(key) => return Self::of_detail(ticket, key),
            TicketFieldSource::Property(property) => property,
        };
        match property {
            TicketProperty::Code => Self::text(&ticket.code),
            TicketProperty::Subject => Self::text(&ticket.subject),
            TicketProperty::Description => optional(&ticket.description),
            TicketProperty::Status => Self::text(&ticket.status_name),
            TicketProperty::StatusGroup => Self::text(ticket.status_group.label()),
            TicketProperty::Type => Self::text(&ticket.type_name),
            TicketProperty::Priority => Self::text(&ticket.priority_name),
            TicketProperty::Team => optional(&ticket.team_name),
            TicketProperty::Assignees => Self::people(&ticket.assignees),
            TicketProperty::Followers => Self::people(&ticket.followers),
            TicketProperty::Tags => Self::text(ticket.tags.join(", ")),
            TicketProperty::Project => optional(&ticket.project_name),
            TicketProperty::Location => optional(&ticket.location_name),
            TicketProperty::Link => optional(&ticket.link_code),
            TicketProperty::Isp => optional(&ticket.isp_name),
            TicketProperty::LinkStage => ticket
                .link_stage
                .map_or(Self::Empty, |stage| Self::text(stage.label())),
            TicketProperty::OtherLinkWorks => {
                ticket.other_link_works.map_or(Self::Empty, Self::yes_or_no)
            }
            TicketProperty::TimeState => ticket
                .times
                .state
                .map_or(Self::Empty, |state| Self::text(state.label())),
            TicketProperty::DueAt => ticket.times.next_due_at.map_or(Self::Empty, Self::Moment),
            TicketProperty::IsForCustomer => Self::yes_or_no(ticket.is_for_customer),
            TicketProperty::AwaitsReply => Self::yes_or_no(ticket.awaits_reply),
            TicketProperty::CreatedBy => optional(&ticket.created_by_name),
            TicketProperty::CreatedAt => Self::Moment(ticket.created_at),
            TicketProperty::UpdatedAt => Self::Moment(ticket.updated_at),
            TicketProperty::ResolvedAt => ticket.resolved_at.map_or(Self::Empty, Self::Moment),
        }
    }

    fn of_detail(ticket: &Ticket, key: &str) -> Self {
        let Some(value) = ticket.details.get(key) else {
            return Self::Empty;
        };
        if let Some(is_yes) = value.as_bool() {
            return Self::yes_or_no(is_yes);
        }
        if let Some(number) = value.as_f64() {
            return Self::Number(number);
        }
        let text = value.as_str().unwrap_or_default();
        text.parse().map_or_else(|_| Self::text(text), Self::Day)
    }
}
