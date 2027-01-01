//! Deciding whether now is the time to tell people.

use chrono::{DateTime, TimeDelta, Utc};

use super::{AlertRuleInput, OpenAlert, OutsideWindow};

/// What to do about an open alert now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextStep {
    /// Nothing.
    Wait,
    /// Count it as sent and list it in RouteDesk, but send no email.
    Skip,
    /// Tell the rule's people, for the first time or again.
    Tell,
    /// Tell the next people, because nobody took care of it.
    Escalate,
}

/// Decides what to do about an open alert.
pub fn next_step(alert: &OpenAlert, rule: &AlertRuleInput, is_paused: bool) -> NextStep {
    if is_paused || !rule.is_on {
        return NextStep::Wait;
    }
    let is_over = |since: Option<DateTime<Utc>>, minutes: u32| {
        since.is_some_and(|since| alert.now - since >= TimeDelta::minutes(minutes.into()))
    };
    let is_waiting_for_help = !alert.is_taken;
    let escalates = is_waiting_for_help
        && alert.escalated_at.is_none()
        && rule
            .escalation
            .as_ref()
            .is_some_and(|next| is_over(alert.first_sent_at, next.after_minutes));
    let repeats = is_waiting_for_help
        && rule
            .repeat_minutes
            .is_some_and(|minutes| is_over(alert.last_sent_at, minutes));

    let step = if alert.first_sent_at.is_none() || repeats {
        NextStep::Tell
    } else if escalates {
        NextStep::Escalate
    } else {
        return NextStep::Wait;
    };
    match &rule.window {
        Some(window) if !window.is_open(alert.local_now) => match window.outside {
            OutsideWindow::Hold => NextStep::Wait,
            // The next person is still told once the window opens.
            OutsideWindow::Drop if step == NextStep::Escalate => NextStep::Wait,
            OutsideWindow::Drop => NextStep::Skip,
        },
        _ => step,
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::alerts::{
        AlertConditions, AlertEscalation, AlertEvent, AlertRecipients, AlertTarget, AlertWindow,
    };

    fn rule() -> AlertRuleInput {
        AlertRuleInput {
            is_on: true,
            conditions: AlertConditions::default(),
            recipients: AlertRecipients::default(),
            on_screen: true,
            by_email: false,
            window: None,
            repeat_minutes: Some(60),
            escalation: Some(AlertEscalation {
                after_minutes: 30,
                recipients: AlertRecipients::default(),
            }),
            subject: None,
            message: None,
        }
    }

    /// An alert that people were told about this many minutes ago.
    fn told(minutes: Option<i64>) -> OpenAlert {
        let now: DateTime<Utc> = "2027-01-01T04:30:00Z".parse().unwrap();
        let sent = minutes.map(|minutes| now - TimeDelta::minutes(minutes));
        OpenAlert {
            id: Uuid::nil(),
            event: AlertEvent::LinkDown,
            target: AlertTarget {
                project_id: None,
                location_id: None,
                link_id: None,
            },
            invoice_id: None,
            ticket_id: None,
            user_ids: Vec::new(),
            subject: String::new(),
            message: String::new(),
            first_sent_at: sent,
            last_sent_at: sent,
            escalated_at: None,
            is_taken: false,
            now,
            local_now: "2027-01-01T10:00:00".parse().unwrap(),
        }
    }

    #[test]
    fn tells_then_escalates_then_reminds() {
        let step = |minutes| next_step(&told(minutes), &rule(), false);
        assert_eq!(step(None), NextStep::Tell);
        assert_eq!(step(Some(29)), NextStep::Wait);
        assert_eq!(step(Some(30)), NextStep::Escalate);
        assert_eq!(step(Some(60)), NextStep::Tell);
    }

    #[test]
    fn stays_quiet_once_somebody_takes_care_or_during_a_pause() {
        let mut taken = told(Some(600));
        taken.is_taken = true;
        assert_eq!(next_step(&taken, &rule(), false), NextStep::Wait);
        assert_eq!(next_step(&told(None), &rule(), true), NextStep::Wait);
    }

    #[test]
    fn outside_the_window_alerts_wait_or_are_dropped() {
        let window = |outside| AlertWindow {
            days: vec![5],
            from: "12:00:00".parse().unwrap(),
            to: "18:00:00".parse().unwrap(),
            outside,
        };
        let mut rule = rule();
        rule.window = Some(window(OutsideWindow::Hold));
        assert_eq!(next_step(&told(None), &rule, false), NextStep::Wait);
        rule.window = Some(window(OutsideWindow::Drop));
        assert_eq!(next_step(&told(None), &rule, false), NextStep::Skip);
    }
}
