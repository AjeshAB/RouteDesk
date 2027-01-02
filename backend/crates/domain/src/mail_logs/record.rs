//! A line of the mail log, as administrators see it.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{MailDirection, MailKind, MailLogStatus};

/// One email that RouteDesk sent or read.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MailLog {
    /// Its id.
    pub id: Uuid,
    /// Whether it went out or came in.
    pub direction: MailDirection,
    /// What it was for.
    pub kind: MailKind,
    /// More about what it was for: the event of a ticket email or alert, the name
    /// of a report, or what became of an email that came in.
    pub detail: Option<String>,
    /// Who sent it. Empty for a sent email while no mail server is set up, because it
    /// only went to the program's log.
    pub from_address: Option<String>,
    /// Who it went to. Empty for one that came in, which went to the mailbox of the
    /// helpdesk.
    pub to_address: Option<String>,
    /// Its subject.
    pub subject: String,
    /// Where it stands.
    pub status: MailLogStatus,
    /// How often sending was tried.
    pub tries: i32,
    /// What the mail server said about the last try, or why it was not sent.
    pub problem: Option<String>,
    /// The ticket that it is about.
    pub ticket_id: Option<Uuid>,
    /// Code of that ticket.
    pub ticket_code: Option<String>,
    /// The customer that it is about.
    pub project_id: Option<Uuid>,
    /// Name of that customer.
    pub project_name: Option<String>,
    /// When it was written down or read.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
    /// When the mail server took it.
    pub sent_at: Option<DateTime<Utc>>,
}

/// What the dashboard shows of the mail log.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MailLogSummary {
    /// The latest emails, newest first.
    pub latest: Vec<MailLog>,
    /// Emails that were given up in the last 7 days.
    pub failed: i64,
    /// Emails that wait to be sent.
    pub queued: i64,
    /// Emails sent in the last 24 hours.
    pub sent_today: i64,
    /// Emails that came in in the last 24 hours.
    pub received_today: i64,
}
