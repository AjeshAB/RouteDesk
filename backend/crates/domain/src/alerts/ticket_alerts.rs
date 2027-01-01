//! Alerts about tickets.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{AlertEvent, AlertRule, AlertTarget, AlertWords, NewAlert, closest_rule};

/// Something about a ticket that people may have to be told.
#[derive(Debug, Clone)]
pub struct TicketAlert {
    /// The ticket.
    pub ticket_id: Uuid,
    /// What it is about.
    pub target: AlertTarget,
    /// Where it is, which decides what time it is.
    pub time_zone: String,
    /// Names for the message.
    pub words: AlertWords,
}

impl TicketAlert {
    /// Writes the alert by the rule that counts. `None` if that is switched off.
    /// `occasion` tells apart things that happen to the same ticket again.
    pub fn write(
        self,
        rules: &[AlertRule],
        event: AlertEvent,
        occasion: &str,
        date: &str,
        user_ids: Vec<Uuid>,
    ) -> Option<NewAlert> {
        let rule = &closest_rule(rules, event, self.target)?.rule;
        if !rule.is_on {
            return None;
        }
        let (subject, message) = rule.wording(event, |name| match name {
            "date" => date.to_owned(),
            _ => self.words.get(name),
        });
        Some(NewAlert {
            event,
            target: self.target,
            invoice_id: None,
            ticket_id: Some(self.ticket_id),
            user_ids,
            time_zone: self.time_zone,
            key: format!("{}:{}:{occasion}", event.as_str(), self.ticket_id),
            subject,
            message,
        })
    }
}

/// How a ticket stands that is not done yet.
#[derive(Debug, Clone)]
pub struct TicketFact {
    /// The ticket.
    pub alert: TicketAlert,
    /// Since when the customer waits for an answer.
    pub waits_since: Option<DateTime<Utc>>,
    /// The first reply: when it counts as near, and when it is due. Empty once it
    /// was given.
    pub first_reply: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// The same for the work as a whole.
    pub resolution: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// Minutes that the time there is ahead of UTC.
    pub utc_offset_minutes: i32,
}

impl TicketFact {
    /// Writes a time as people there read it: "1 Jan 2027, 2:05 PM".
    fn local_time(&self, at: DateTime<Utc>) -> String {
        super::live_link::local_time(at, self.utc_offset_minutes)
    }
}

/// Lists the alerts about tickets that are true now.
///
/// A customer who writes twice is reported twice. A target is reported once as
/// near and once as missed, however often the ticket is paused.
pub fn ticket_fact_alerts(
    facts: &[TicketFact],
    rules: &[AlertRule],
    now: DateTime<Utc>,
) -> Vec<NewAlert> {
    let mut alerts = Vec::new();
    for fact in facts {
        if let Some(since) = fact.waits_since {
            alerts.extend(fact.alert.clone().write(
                rules,
                AlertEvent::TicketReplied,
                &since.timestamp_micros().to_string(),
                &fact.local_time(since),
                Vec::new(),
            ));
        }
        for (name, what, times) in [
            ("first_reply", "The first reply", fact.first_reply),
            ("resolution", "The work", fact.resolution),
        ] {
            let Some((warn_at, due_at)) = times else {
                continue;
            };
            let event = if due_at <= now {
                AlertEvent::TicketLate
            } else if warn_at <= now {
                AlertEvent::TicketDueSoon
            } else {
                continue;
            };
            let mut alert = fact.alert.clone();
            what.clone_into(&mut alert.words.what);
            alerts.extend(alert.write(rules, event, name, &fact.local_time(due_at), Vec::new()));
        }
    }
    alerts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::{AlertConditions, AlertOwner, AlertRecipients, AlertRuleInput};

    fn at(text: &str) -> DateTime<Utc> {
        format!("2027-01-01T{text}:00Z").parse().unwrap()
    }

    fn rule(event: AlertEvent, is_on: bool) -> AlertRule {
        AlertRule {
            id: Uuid::nil(),
            event,
            owner: AlertOwner::COMPANY,
            rule: AlertRuleInput {
                is_on,
                conditions: AlertConditions::default(),
                recipients: AlertRecipients::default(),
                on_screen: true,
                by_email: false,
                window: None,
                repeat_minutes: None,
                escalation: None,
                subject: None,
                message: None,
            },
        }
    }

    fn fact() -> TicketFact {
        TicketFact {
            alert: TicketAlert {
                ticket_id: Uuid::from_u128(1),
                target: AlertTarget {
                    project_id: None,
                    location_id: None,
                    link_id: None,
                },
                time_zone: "Asia/Kolkata".to_owned(),
                words: AlertWords {
                    ticket: "TKT-1 No internet".to_owned(),
                    ..AlertWords::default()
                },
            },
            waits_since: None,
            first_reply: Some((at("08:00"), at("09:00"))),
            resolution: Some((at("10:00"), at("12:00"))),
            utc_offset_minutes: 330,
        }
    }

    #[test]
    fn a_target_is_near_first_and_then_missed() {
        let rules = [
            rule(AlertEvent::TicketDueSoon, true),
            rule(AlertEvent::TicketLate, true),
        ];
        let events = |now| -> Vec<_> {
            ticket_fact_alerts(&[fact()], &rules, now)
                .into_iter()
                .map(|alert| alert.event)
                .collect()
        };
        assert!(events(at("07:59")).is_empty());
        assert_eq!(events(at("08:00")), [AlertEvent::TicketDueSoon]);
        assert_eq!(
            events(at("10:30")),
            [AlertEvent::TicketLate, AlertEvent::TicketDueSoon]
        );
        let late = ticket_fact_alerts(&[fact()], &rules, at("09:00"));
        assert_eq!(late[0].subject, "Late: TKT-1 No internet");
        assert_eq!(
            late[0].message,
            "The first reply was due on 1 Jan 2027, 2:30 PM."
        );
    }

    #[test]
    fn nobody_hears_about_an_event_that_is_off() {
        let rules = [rule(AlertEvent::TicketLate, false)];
        assert!(ticket_fact_alerts(&[fact()], &rules, at("20:00")).is_empty());
    }

    #[test]
    fn every_message_of_a_customer_is_news() {
        let rules = [rule(AlertEvent::TicketReplied, true)];
        let key = |since| {
            let mut fact = fact();
            fact.waits_since = Some(at(since));
            ticket_fact_alerts(&[fact], &rules, at("07:00"))[0]
                .key
                .clone()
        };
        assert_eq!(key("05:00"), key("05:00"));
        assert_ne!(key("05:00"), key("06:00"));
    }
}
