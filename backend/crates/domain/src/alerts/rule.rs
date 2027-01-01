//! Rules: when to tell whom, and how.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AlertConditions, AlertEvent, AlertEventInfo, AlertOwner, AlertRecipients, AlertTarget,
    AlertWindow,
};
use crate::shared::{
    DomainError, Validator, explain_placeholder, fill_in, tidy, unknown_placeholder,
};

/// Every placeholder that a message can use.
pub(super) const PLACEHOLDERS: [&str; 10] = [
    "project", "location", "link", "isp", "ticket", "person", "what", "date", "when", "amount",
];

/// Shortest and longest time between reminders, in minutes.
const REPEAT_RANGE: std::ops::RangeInclusive<u32> = 5..=10_080;

/// What happens when nobody takes care of an alert.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AlertEscalation {
    /// Minutes after the first message.
    pub after_minutes: u32,
    /// Who is told then.
    pub recipients: AlertRecipients,
}

/// Everything that can be set about an event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AlertRuleInput {
    /// Whether anybody is told at all.
    pub is_on: bool,
    /// How bad or how near it has to be.
    #[serde(default)]
    pub conditions: AlertConditions,
    /// Who is told.
    #[serde(default)]
    pub recipients: AlertRecipients,
    /// Whether staff see it in RouteDesk.
    pub on_screen: bool,
    /// Whether it goes out by email.
    pub by_email: bool,
    /// When people want to be told. Empty for any time.
    pub window: Option<AlertWindow>,
    /// Minutes between reminders, for events that go on.
    pub repeat_minutes: Option<u32>,
    /// Who is told next, for events that go on.
    pub escalation: Option<AlertEscalation>,
    /// Title of the message. Empty for the standard one.
    pub subject: Option<String>,
    /// Text of the message. Empty for the standard one.
    pub message: Option<String>,
}

impl AlertRuleInput {
    /// Writes the title and the text of a message, in the rule's own words or the
    /// standard ones. `value_of` gives the values of the placeholders.
    pub(super) fn wording(
        &self,
        event: AlertEvent,
        value_of: impl Fn(&str) -> String,
    ) -> (String, String) {
        let info = event.info();
        let write = |own: &Option<String>, standard| {
            fill_in(own.as_deref().unwrap_or(standard), &PLACEHOLDERS, &value_of)
        };
        (
            write(&self.subject, info.default_subject),
            write(&self.message, info.default_message),
        )
    }

    /// Cleans and checks the input.
    pub fn checked(self, event: AlertEvent) -> Result<Self, DomainError> {
        let info = event.info();
        let is_lasting = info.is_lasting;
        let mut validator = Validator::default();
        let by_email = self.by_email;
        let input = Self {
            conditions: self.conditions.checked(event, &mut validator),
            recipients: {
                let mut recipients = self.recipients.checked(by_email, "emails", &mut validator);
                recipients.invoice_emails &= event == AlertEvent::InvoiceDue;
                recipients.fit_to(&info, "recipients", &mut validator)
            },
            window: self.window.map(|window| window.checked(&mut validator)),
            repeat_minutes: self.repeat_minutes.filter(|_| is_lasting),
            escalation: self
                .escalation
                .filter(|_| is_lasting)
                .map(|escalation| AlertEscalation {
                    recipients: escalation
                        .recipients
                        .checked(by_email, "escalation_emails", &mut validator)
                        .fit_to(&info, "escalation_recipients", &mut validator),
                    ..escalation
                }),
            // Nobody writes an email with a line break in its subject.
            subject: tidy(self.subject).map(|text| text.replace(['\r', '\n'], " ")),
            message: tidy(self.message),
            ..self
        };
        for (field, text, max) in [
            ("subject", &input.subject, 150),
            ("message", &input.message, 2000),
        ] {
            validator.optional_text(field, text.as_ref(), max);
            let unknown = text
                .as_deref()
                .and_then(|text| unknown_placeholder(text, &PLACEHOLDERS));
            if let Some(name) = unknown {
                validator.check(field, false, &explain_placeholder(name, &PLACEHOLDERS));
            }
        }
        validator
            .check(
                "on_screen",
                !input.is_on || input.on_screen || input.by_email,
                "Choose how people are told, or switch the alert off.",
            )
            .check(
                "recipients",
                !input.is_on || info.is_personal || !input.recipients.is_empty(),
                "Choose who is told, or switch the alert off.",
            )
            .check(
                "repeat_minutes",
                input
                    .repeat_minutes
                    .is_none_or(|minutes| REPEAT_RANGE.contains(&minutes)),
                "Use a number from 5 to 10080.",
            );
        if let Some(escalation) = &input.escalation {
            validator
                .check(
                    "escalation_after",
                    REPEAT_RANGE.contains(&escalation.after_minutes),
                    "Use a number from 5 to 10080.",
                )
                .check(
                    "escalation_recipients",
                    !escalation.recipients.is_empty(),
                    "Choose who is told next.",
                );
        }
        validator.finish()?;
        Ok(input)
    }
}

/// A stored rule.
#[derive(Debug, Clone, Serialize)]
pub struct AlertRule {
    /// Rule id.
    pub id: Uuid,
    /// The event it is for.
    pub event: AlertEvent,
    /// What it applies to.
    pub owner: AlertOwner,
    /// Its settings.
    pub rule: AlertRuleInput,
}

/// The rule that counts for a record, and where it comes from.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EffectiveAlertRule {
    /// The event.
    pub event: AlertEventInfo,
    /// Where the rule was set: on the record itself, or further up.
    pub source: AlertOwner,
    /// The rule.
    pub rule: AlertRuleInput,
}

/// Finds the rule that counts for an event: the one closest to the target.
pub fn closest_rule(
    rules: &[AlertRule],
    event: AlertEvent,
    target: AlertTarget,
) -> Option<&AlertRule> {
    target.owners().find_map(|owner| {
        rules
            .iter()
            .find(|rule| rule.event == event && rule.owner == owner)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::AlertOwnerKind;

    fn input() -> AlertRuleInput {
        AlertRuleInput {
            is_on: true,
            conditions: AlertConditions {
                days_late: Some(1),
                days_before: vec![7, 30, 7],
                ..AlertConditions::default()
            },
            recipients: AlertRecipients {
                user_ids: vec![Uuid::nil()],
                ..AlertRecipients::default()
            },
            on_screen: true,
            by_email: false,
            window: None,
            repeat_minutes: Some(60),
            escalation: None,
            subject: Some(" ".to_owned()),
            message: None,
        }
    }

    #[test]
    fn only_lasting_events_are_repeated() {
        let late = input().checked(AlertEvent::InstallationLate).unwrap();
        assert_eq!((late.repeat_minutes, late.subject), (Some(60), None));
        let ending = input().checked(AlertEvent::DateEnding).unwrap();
        assert_eq!(ending.repeat_minutes, None);
        assert_eq!(ending.conditions.days_before, [30, 7]);
    }

    #[test]
    fn somebody_has_to_be_told_somehow() {
        let event = AlertEvent::InstallationLate;
        let mut nobody = input();
        nobody.recipients = AlertRecipients::default();
        assert!(nobody.clone().checked(event).is_err());
        nobody.is_on = false;
        assert!(nobody.checked(event).is_ok());

        // An address without email would never hear anything.
        let mut address = input();
        address.recipients.emails = vec![" NOC@Example.com ".to_owned()];
        assert!(address.clone().checked(event).is_err());
        address.by_email = true;
        let address = address.checked(event).unwrap();
        assert_eq!(address.recipients.emails, ["noc@example.com"]);
    }

    #[test]
    fn refuses_unknown_placeholders() {
        let mut rule = input();
        rule.message = Some("At {site}".to_owned());
        assert!(rule.checked(AlertEvent::InstallationLate).is_err());
    }

    #[test]
    fn the_closest_rule_counts() {
        let (project, location, link) =
            (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let rule = |kind, id| AlertRule {
            id: Uuid::nil(),
            event: AlertEvent::LinkDown,
            owner: AlertOwner { kind, id },
            rule: input(),
        };
        let rules = [
            rule(AlertOwnerKind::Company, None),
            rule(AlertOwnerKind::Location, Some(location)),
        ];
        let source = |location_id, link_id| {
            let target = AlertTarget {
                project_id: Some(project),
                location_id,
                link_id,
            };
            closest_rule(&rules, AlertEvent::LinkDown, target)
                .unwrap()
                .owner
                .kind
        };
        assert_eq!(source(Some(location), Some(link)), AlertOwnerKind::Location);
        assert_eq!(source(Some(link), Some(link)), AlertOwnerKind::Company);
        assert_eq!(source(None, None), AlertOwnerKind::Company);
    }
}
