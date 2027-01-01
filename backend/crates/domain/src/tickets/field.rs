//! What tickets can be filtered, sorted and grouped by, and what lists can show.

use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    fields::{FieldType, RecordField, RecordFields},
    shared::stored_enum,
};

/// Stands before the keys of optional details, so that they cannot clash with
/// what every ticket has.
const DETAIL_PREFIX: &str = "details.";

stored_enum! {
    /// Something that every ticket has room for.
    pub enum TicketProperty {
        /// The readable code.
        Code = "code",
        /// The subject.
        Subject = "subject",
        /// The description.
        Description = "description",
        /// The status.
        Status = "status",
        /// What the status means.
        StatusGroup = "status_group",
        /// The type.
        Type = "type",
        /// The priority.
        Priority = "priority",
        /// The team.
        Team = "team",
        /// The people who work on it.
        Assignees = "assignees",
        /// The people who follow it.
        Followers = "followers",
        /// The tags.
        Tags = "tags",
        /// Name of the project.
        Project = "project",
        /// Name of the location.
        Location = "location",
        /// Code of the link.
        Link = "link",
        /// Name of the link's provider.
        Isp = "isp",
        /// Where the link stands.
        LinkStage = "link_stage",
        /// Whether the location has another link that works.
        OtherLinkWorks = "other_link_works",
        /// Whether it is on time, due soon or late.
        TimeState = "time_state",
        /// The next time that somebody waits for.
        DueAt = "due_at",
        /// Whether the customer sees it.
        IsForCustomer = "is_for_customer",
        /// Whether the customer waits for an answer.
        AwaitsReply = "awaits_reply",
        /// Who raised it.
        CreatedBy = "created_by",
        /// When it was raised.
        CreatedAt = "created_at",
        /// When it last changed.
        UpdatedAt = "updated_at",
        /// When it was done.
        ResolvedAt = "resolved_at",
    }
}

impl TicketProperty {
    /// Every property, in the order in which people see them.
    const ALL: [Self; 25] = [
        Self::Code,
        Self::Subject,
        Self::Description,
        Self::Status,
        Self::StatusGroup,
        Self::Type,
        Self::Priority,
        Self::Team,
        Self::Assignees,
        Self::Followers,
        Self::Tags,
        Self::Project,
        Self::Location,
        Self::Link,
        Self::Isp,
        Self::LinkStage,
        Self::OtherLinkWorks,
        Self::TimeState,
        Self::DueAt,
        Self::IsForCustomer,
        Self::AwaitsReply,
        Self::CreatedBy,
        Self::CreatedAt,
        Self::UpdatedAt,
        Self::ResolvedAt,
    ];

    /// Its name on screen.
    fn label(self) -> &'static str {
        match self {
            Self::Code => "Number",
            Self::Subject => "Subject",
            Self::Description => "Description",
            Self::Status => "Status",
            Self::StatusGroup => "Status group",
            Self::Type => "Type",
            Self::Priority => "Priority",
            Self::Team => "Team",
            Self::Assignees => "Assigned to",
            Self::Followers => "Followed by",
            Self::Tags => "Tags",
            Self::Project => "Project",
            Self::Location => "Location",
            Self::Link => "Link",
            Self::Isp => "ISP",
            Self::LinkStage => "Step of the link",
            Self::OtherLinkWorks => "Another link there works",
            Self::TimeState => "Time",
            Self::DueAt => "Due",
            Self::IsForCustomer => "Shown to the customer",
            Self::AwaitsReply => "Customer waits for an answer",
            Self::CreatedBy => "Raised by",
            Self::CreatedAt => "Raised",
            Self::UpdatedAt => "Last change",
            Self::ResolvedAt => "Done",
        }
    }

    /// How it is compared.
    fn kind(self) -> FieldType {
        match self {
            Self::Status
            | Self::StatusGroup
            | Self::Type
            | Self::Priority
            | Self::Team
            | Self::Assignees
            | Self::Followers
            | Self::Tags
            | Self::TimeState
            | Self::LinkStage => FieldType::Choice,
            Self::IsForCustomer | Self::AwaitsReply | Self::OtherLinkWorks => FieldType::YesNo,
            Self::CreatedAt | Self::UpdatedAt | Self::ResolvedAt | Self::DueAt => FieldType::Date,
            Self::Description => FieldType::LongText,
            _ => FieldType::Text,
        }
    }
}

/// Where the value of a field is found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TicketFieldSource {
    /// Something that every ticket has room for.
    Property(TicketProperty),
    /// An optional detail with this key.
    Detail(String),
}

/// Something about tickets that lists can work with.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketField {
    /// Stable name, as used in filters and views.
    pub key: String,
    /// Name shown to people.
    pub label: String,
    /// What it holds.
    pub kind: FieldType,
    /// The possible values of a detail with choices. Empty for everything else.
    pub options: Vec<String>,
    /// Whether it is offered. A hidden detail still works in older views.
    pub is_shown: bool,
    /// Whether tickets can be sorted by it.
    pub can_sort: bool,
    /// Whether tickets can be grouped by it, also as columns of the board.
    pub can_group: bool,
    /// Where its value is found.
    #[serde(skip)]
    pub source: TicketFieldSource,
}

impl TicketField {
    fn property(property: TicketProperty) -> Self {
        let kind = property.kind();
        let has_many = matches!(
            property,
            TicketProperty::Assignees | TicketProperty::Followers | TicketProperty::Tags
        );
        Self {
            key: property.as_str().to_owned(),
            label: property.label().to_owned(),
            kind,
            options: Vec::new(),
            is_shown: true,
            can_sort: kind != FieldType::LongText && !has_many,
            can_group: property != TicketProperty::Followers
                && matches!(kind, FieldType::Choice | FieldType::YesNo)
                || matches!(property, TicketProperty::Project | TicketProperty::Isp),
            source: TicketFieldSource::Property(property),
        }
    }

    fn detail(field: &RecordField) -> Self {
        Self {
            key: format!("{DETAIL_PREFIX}{}", field.key),
            label: field.label.clone(),
            kind: field.field_type,
            options: field.options.clone(),
            is_shown: field.rule.is_shown,
            can_sort: field.field_type != FieldType::LongText,
            can_group: matches!(field.field_type, FieldType::Choice | FieldType::YesNo),
            source: TicketFieldSource::Detail(field.key.clone()),
        }
    }
}

/// Everything that lists of tickets can work with.
#[derive(Debug, Clone)]
pub struct TicketFields(Vec<TicketField>);

impl TicketFields {
    /// Puts the properties of tickets and their details together.
    pub fn new(details: &RecordFields) -> Self {
        let properties = TicketProperty::ALL.into_iter().map(TicketField::property);
        Self(
            properties
                .chain(details.iter().map(TicketField::detail))
                .collect(),
        )
    }

    /// Finds an optional detail by the key that tickets store it under.
    pub fn find_detail(&self, key: &str) -> Option<&TicketField> {
        self.find(&format!("{DETAIL_PREFIX}{key}"))
    }

    /// Finds a field by its key.
    pub fn find(&self, key: &str) -> Option<&TicketField> {
        self.0.iter().find(|field| field.key == key)
    }

    /// Those that are offered, in order.
    pub fn into_shown(self) -> Vec<TicketField> {
        self.0.into_iter().filter(|field| field.is_shown).collect()
    }
}
