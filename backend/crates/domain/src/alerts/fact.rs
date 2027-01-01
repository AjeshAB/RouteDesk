//! Turning dates in the records into alerts.

use chrono::NaiveDate;
use uuid::Uuid;

use super::{AlertEvent, AlertRuleInput, AlertTarget};

/// Values for the placeholders of a message. Empty where they do not apply.
#[derive(Debug, Clone, Default)]
pub struct AlertWords {
    /// Name of the project.
    pub project: String,
    /// Name of the location.
    pub location: String,
    /// Code of the link.
    pub link: String,
    /// Name of the ISP.
    pub isp: String,
    /// What the date belongs to, such as "Lock-in" or an invoice number.
    pub what: String,
    /// Money, with its currency.
    pub amount: String,
    /// Code and subject of the ticket.
    pub ticket: String,
    /// Who did it.
    pub person: String,
}

impl AlertWords {
    /// The value of a placeholder that does not depend on the time.
    pub(super) fn get(&self, name: &str) -> String {
        let value = match name {
            "project" => &self.project,
            "location" => &self.location,
            "link" => &self.link,
            "isp" => &self.isp,
            "what" => &self.what,
            "amount" => &self.amount,
            "ticket" => &self.ticket,
            "person" => &self.person,
            _ => return String::new(),
        };
        value.clone()
    }
}

/// A date that somebody may have to be told about.
#[derive(Debug, Clone)]
pub struct AlertFact {
    /// What it would be reported as.
    pub event: AlertEvent,
    /// Names the date, so that it is reported only once.
    pub key: String,
    /// What it is about.
    pub target: AlertTarget,
    /// The invoice, if it is about one.
    pub invoice_id: Option<Uuid>,
    /// Where it is, which decides what time it is.
    pub time_zone: String,
    /// Today's date there.
    pub today: NaiveDate,
    /// The date itself.
    pub date: NaiveDate,
    /// What to say about it.
    pub words: AlertWords,
}

/// An alert that is due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAlert {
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
    /// Where it is, which decides what time it is.
    pub time_zone: String,
    /// The same for every run that finds it.
    pub key: String,
    /// Title of the message.
    pub subject: String,
    /// Text of the message.
    pub message: String,
}

impl AlertFact {
    /// Applies a rule. `None` if nobody has to be told, or not yet.
    pub fn apply(&self, rule: &AlertRuleInput) -> Option<NewAlert> {
        if !rule.is_on {
            return None;
        }
        let days_left = (self.date - self.today).num_days();
        let conditions = &rule.conditions;
        let key = match self.event {
            AlertEvent::InstallationLate => {
                let is_late = -days_left >= i64::from(conditions.days_late.unwrap_or(1));
                is_late.then(|| self.key.clone())?
            }
            // A message of its own for every day on the lists.
            _ => format!("{}:{}", self.key, conditions.day_reached(days_left)?),
        };
        let (subject, message) = rule.wording(self.event, |name| self.word(name, days_left));
        Some(NewAlert {
            event: self.event,
            target: self.target,
            invoice_id: self.invoice_id,
            ticket_id: None,
            user_ids: Vec::new(),
            time_zone: self.time_zone.clone(),
            key,
            subject,
            message,
        })
    }

    /// The value of a placeholder.
    fn word(&self, name: &str, days_left: i64) -> String {
        match name {
            "date" => self.date.format("%-d %b %Y").to_string(),
            "when" => describe_distance(days_left),
            _ => self.words.get(name),
        }
    }
}

/// Says how far away a day is, such as "in 7 days".
fn describe_distance(days_left: i64) -> String {
    match days_left {
        0 => "today".to_owned(),
        1 => "tomorrow".to_owned(),
        -1 => "yesterday".to_owned(),
        days if days > 0 => format!("in {days} days"),
        days => format!("{} days ago", -days),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::{AlertConditions, AlertRecipients};

    fn rule(conditions: AlertConditions) -> AlertRuleInput {
        AlertRuleInput {
            is_on: true,
            conditions,
            recipients: AlertRecipients::default(),
            on_screen: true,
            by_email: false,
            window: None,
            repeat_minutes: None,
            escalation: None,
            subject: None,
            message: None,
        }
    }

    fn fact(event: AlertEvent, date: &str) -> AlertFact {
        AlertFact {
            event,
            key: "x".to_owned(),
            target: AlertTarget {
                project_id: None,
                location_id: None,
                link_id: None,
            },
            invoice_id: None,
            time_zone: "Asia/Kolkata".to_owned(),
            today: "2027-01-10".parse().unwrap(),
            date: date.parse().unwrap(),
            words: AlertWords {
                project: "Acme".to_owned(),
                what: "Customer contract".to_owned(),
                ..AlertWords::default()
            },
        }
    }

    #[test]
    fn a_date_is_reported_once_for_each_day_on_the_list() {
        let rule = rule(AlertConditions {
            days_before: vec![30, 7],
            ..AlertConditions::default()
        });
        let apply = |date| fact(AlertEvent::DateEnding, date).apply(&rule);
        assert_eq!(apply("2027-03-10"), None);
        assert_eq!(apply("2027-01-09"), None);
        assert_eq!(apply("2027-02-01").unwrap().key, "x:30");
        let near = apply("2027-01-17").unwrap();
        assert_eq!(near.key, "x:7");
        assert_eq!(near.subject, "Customer contract ends on 17 Jan 2027: Acme");
        assert_eq!(
            near.message,
            "Customer contract ends on 17 Jan 2027, in 7 days.\n\nProject: Acme"
        );
    }

    #[test]
    fn an_installation_is_late_after_its_days() {
        let mut rule = rule(AlertConditions {
            days_late: Some(2),
            ..AlertConditions::default()
        });
        let apply = |rule: &AlertRuleInput, date| {
            fact(AlertEvent::InstallationLate, date)
                .apply(rule)
                .is_some()
        };
        assert!(!apply(&rule, "2027-01-09"));
        assert!(apply(&rule, "2027-01-08"));
        rule.is_on = false;
        assert!(!apply(&rule, "2027-01-08"));
    }
}
