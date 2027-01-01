//! Alerts that were raised.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{AlertEvent, AlertTarget};

/// An alert as the people see it who were told.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Alert {
    /// Alert id.
    pub id: Uuid,
    /// What happened.
    pub event: AlertEvent,
    /// The project it is about. Empty for a ticket about none.
    pub project_id: Option<Uuid>,
    /// The location, unless it is about the whole project.
    pub location_id: Option<Uuid>,
    /// The link, unless it is about more than one.
    pub link_id: Option<Uuid>,
    /// The invoice, if it is about one.
    pub invoice_id: Option<Uuid>,
    /// The ticket, if it is about one.
    pub ticket_id: Option<Uuid>,
    /// Title.
    pub subject: String,
    /// Text.
    pub message: String,
    /// Whether the person has seen it.
    pub is_read: bool,
    /// When it was first noticed.
    pub opened_at: DateTime<Utc>,
    /// When it stopped being true. Empty while it lasts.
    pub closed_at: Option<DateTime<Utc>>,
    /// Who takes care of it, which stops reminders.
    pub taken_by_name: Option<String>,
    /// Since when.
    pub taken_at: Option<DateTime<Utc>>,
}

/// An alert that is still true, as the timer sees it.
#[derive(Debug, Clone)]
pub struct OpenAlert {
    /// Alert id.
    pub id: Uuid,
    /// What happened.
    pub event: AlertEvent,
    /// What it is about.
    pub target: AlertTarget,
    /// The invoice, if it is about one.
    pub invoice_id: Option<Uuid>,
    /// The ticket, if it is about one.
    pub ticket_id: Option<Uuid>,
    /// People who are told besides those whom the rule names.
    pub user_ids: Vec<Uuid>,
    /// Title.
    pub subject: String,
    /// Text.
    pub message: String,
    /// When people were first told. Empty if they were not yet.
    pub first_sent_at: Option<DateTime<Utc>>,
    /// When they were last told.
    pub last_sent_at: Option<DateTime<Utc>>,
    /// When the next person was told.
    pub escalated_at: Option<DateTime<Utc>>,
    /// Whether somebody takes care of it.
    pub is_taken: bool,
    /// Time now.
    pub now: DateTime<Utc>,
    /// Time now at the place it is about.
    pub local_now: NaiveDateTime,
}
