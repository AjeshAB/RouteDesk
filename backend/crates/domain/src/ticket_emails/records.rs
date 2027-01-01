//! What administrators see of the mail server.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::IncomingOutcome;

/// Whether emails go out and come in.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MailStatus {
    /// The address that emails come from. Empty if no mail server is set up.
    pub sender: Option<String>,
    /// The mailbox that is read. Empty if none is set up.
    pub inbox: Option<String>,
    /// When it was last read without a problem.
    pub read_at: Option<DateTime<Utc>>,
    /// Why it cannot be read at the moment.
    pub inbox_problem: Option<String>,
    /// Emails about tickets that wait to be sent.
    pub waiting: i64,
    /// Why the last of them could not be sent yet.
    pub sending_problem: Option<String>,
    /// Emails about tickets that were given up in the last 7 days.
    pub failed: i64,
}

/// An email that came in.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReceivedEmail {
    /// Its id.
    pub id: Uuid,
    /// Address of the sender. Empty if it could not be read.
    pub address: Option<String>,
    /// Its subject.
    pub subject: Option<String>,
    /// When RouteDesk read it.
    pub received_at: DateTime<Utc>,
    /// What became of it.
    pub outcome: IncomingOutcome,
    /// The ticket that it is in.
    pub ticket_id: Option<Uuid>,
    /// Code of that ticket.
    pub ticket_code: Option<String>,
}
