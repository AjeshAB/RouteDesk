//! A report with its schedule and its recipients.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{ReportKind, ReportRecipients, ReportSchedule};
use crate::shared::{DomainError, Validator, tidy_required};

/// Everything that can be set about a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct EmailReportInput {
    /// Unique name, which is also in the email.
    pub name: String,
    /// What is in it.
    pub kind: ReportKind,
    /// Whether it goes out.
    pub is_on: bool,
    /// Only tickets of this team. Empty for all teams.
    pub team_id: Option<Uuid>,
    /// When it goes out.
    pub schedule: ReportSchedule,
    /// Who gets it.
    #[serde(default)]
    pub recipients: ReportRecipients,
    /// For payments: how many days ahead it looks. 0 lists only what is late or due
    /// today.
    #[serde(default)]
    pub days_ahead: u32,
    /// Whether no email goes out if there is nothing to report.
    pub skips_empty: bool,
}

impl EmailReportInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let input = Self {
            name: tidy_required(&self.name),
            team_id: self.team_id.filter(|_| self.kind.has_team()),
            schedule: self.schedule.checked(&mut validator),
            recipients: self.recipients.checked(&mut validator),
            days_ahead: if self.kind.has_days_ahead() {
                self.days_ahead
            } else {
                0
            },
            ..self
        };
        validator
            .text("name", &input.name, 80)
            .check(
                "recipients",
                !input.is_on || !input.recipients.is_empty(),
                "Choose who gets the report, or switch it off.",
            )
            .check(
                "days_ahead",
                input.days_ahead <= 90,
                "Enter a number of days up to 90.",
            )
            .finish()?;
        Ok(input)
    }
}

/// A stored report.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EmailReport {
    /// Its id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: EmailReportInput,
    /// Name of the team.
    pub team_name: Option<String>,
    /// Up to when its times were dealt with, by the local time.
    #[serde(skip)]
    pub handled_until: NaiveDateTime,
    /// The last email. Empty if there was none yet.
    pub last_run: Option<LastReportRun>,
}

/// What became of the last email of a report.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LastReportRun {
    /// When it was written.
    pub at: DateTime<Utc>,
    /// To how many addresses it went.
    pub sent: i64,
    /// How many still wait.
    pub waiting: i64,
    /// For how many it was given up.
    pub failed: i64,
    /// What the mail server said about one that did not go out.
    pub problem: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::email_reports::ReportFrequency;

    fn input() -> EmailReportInput {
        EmailReportInput {
            name: " Overdue ".to_owned(),
            kind: ReportKind::UnpaidInvoices,
            is_on: true,
            team_id: Some(Uuid::nil()),
            schedule: ReportSchedule {
                frequency: ReportFrequency::Daily,
                weekdays: vec![2, 1, 1],
                month_day: 1,
                at: "09:00:00".parse().unwrap(),
            },
            recipients: ReportRecipients {
                emails: vec![" Boss@Example.com ".to_owned(), String::new()],
                ..ReportRecipients::default()
            },
            days_ahead: 7,
            skips_empty: true,
        }
    }

    #[test]
    fn cleans_the_input() {
        let input = input().checked().unwrap();
        assert_eq!(input.name, "Overdue");
        // Invoices belong to no team.
        assert_eq!(input.team_id, None);
        assert_eq!(input.schedule.weekdays, [1, 2]);
        assert_eq!(input.recipients.emails, ["boss@example.com"]);
    }

    #[test]
    fn needs_somebody_who_gets_it_once_it_is_on() {
        let nobody = EmailReportInput {
            recipients: ReportRecipients::default(),
            ..input()
        };
        assert!(nobody.clone().checked().is_err());
        let off = EmailReportInput {
            is_on: false,
            ..nobody
        };
        assert!(off.checked().is_ok());
    }
}
