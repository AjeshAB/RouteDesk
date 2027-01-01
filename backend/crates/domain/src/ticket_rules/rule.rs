//! A rule, and whether an event starts it.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{RuleAction, RuleField, RuleTrigger};
use crate::{
    shared::{DomainError, Validator, tidy_required},
    tickets::{TicketCondition, TicketFields, TicketFilter, TicketQuery, TicketViewer},
};

/// Most actions of one rule.
const MAX_ACTIONS: usize = 10;
/// Longest silence that a rule can wait for: 90 days.
const MAX_HOURS: u32 = 90 * 24;

/// A rule that changes tickets by itself.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct TicketRule {
    /// Rule id.
    pub id: Uuid,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: TicketRuleInput,
}

/// What an administrator enters for a rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TicketRuleInput {
    /// Unique name. The timeline shows it next to everything that the rule does.
    pub name: String,
    /// Whether it acts at all.
    pub is_active: bool,
    /// What starts it.
    pub trigger: RuleTrigger,
    /// For changes: only when one of these changed. Empty for any change.
    #[serde(default)]
    pub changed_fields: Vec<RuleField>,
    /// For silence: how many hours.
    #[serde(default)]
    pub after_hours: Option<u32>,
    /// What the ticket has to meet, all of it. The same as the filters of a list.
    #[serde(default)]
    pub conditions: Vec<TicketCondition>,
    /// What it does, in order.
    pub actions: Vec<RuleAction>,
}

impl TicketRuleInput {
    /// Cleans and checks the input.
    pub fn checked(self, fields: &TicketFields) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            changed_fields: match self.trigger {
                RuleTrigger::Changed => self.changed_fields,
                _ => Vec::new(),
            },
            after_hours: self
                .after_hours
                .filter(|_| self.trigger == RuleTrigger::Silent),
            ..self
        };
        let needs_hours = input.trigger == RuleTrigger::Silent;
        let problem = input.actions.iter().find_map(RuleAction::problem);
        let asks_who_looks = input
            .conditions
            .iter()
            .flat_map(|condition| &condition.values)
            .any(|value| value == "me" || value == "mine");
        Validator::default()
            .text("name", &input.name, 80)
            .check(
                "after_hours",
                !needs_hours
                    || input
                        .after_hours
                        .is_some_and(|hours| (1..=MAX_HOURS).contains(&hours)),
                &format!("Enter a number of hours from 1 to {MAX_HOURS}."),
            )
            .check(
                "conditions",
                !asks_who_looks,
                "A rule has nobody who looks at it, so \"me\" and \"my teams\" mean nothing. \
                 Choose names.",
            )
            .check(
                "actions",
                !input.actions.is_empty() && input.actions.len() <= MAX_ACTIONS,
                &format!("Choose between 1 and {MAX_ACTIONS} things to do."),
            )
            .check(
                "actions",
                problem.is_none(),
                problem.as_deref().unwrap_or_default(),
            )
            .finish()?;
        input
            .filter(fields, &TicketViewer::nobody(0))
            .map_err(|error| match error {
                // The form calls them conditions, not a query.
                DomainError::Validation(problems) => DomainError::field(
                    "conditions",
                    problems.into_values().collect::<Vec<_>>().join(" "),
                ),
                other => other,
            })?;
        Ok(input)
    }

    /// The conditions in the form that finds tickets.
    pub fn filter(
        &self,
        fields: &TicketFields,
        viewer: &TicketViewer,
    ) -> Result<TicketFilter, DomainError> {
        let query = TicketQuery {
            conditions: self.conditions.clone(),
            ..TicketQuery::default()
        };
        query.resolve(fields, viewer)
    }

    /// Whether an event starts the rule. `changed` is what was changed.
    pub fn starts_with(&self, trigger: RuleTrigger, changed: &[RuleField]) -> bool {
        self.is_active
            && self.trigger == trigger
            && (trigger != RuleTrigger::Changed
                || self.changed_fields.is_empty()
                || self
                    .changed_fields
                    .iter()
                    .any(|field| changed.contains(field)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fields::{RecordFields, RecordKind},
        tickets::TicketOperator,
    };

    fn fields() -> TicketFields {
        TicketFields::new(&RecordFields::new(RecordKind::Ticket, &[], &[]))
    }

    fn rule(trigger: RuleTrigger) -> TicketRuleInput {
        TicketRuleInput {
            name: "Tell the lead".to_owned(),
            is_active: true,
            trigger,
            changed_fields: Vec::new(),
            after_hours: None,
            conditions: Vec::new(),
            actions: vec![RuleAction::Note {
                text: "Look at {location}".to_owned(),
            }],
        }
    }

    fn condition(field: &str, value: &str) -> TicketCondition {
        TicketCondition {
            field: field.to_owned(),
            operator: TicketOperator::IsAnyOf,
            values: vec![value.to_owned()],
        }
    }

    #[test]
    fn a_rule_has_to_be_complete() {
        let is_fine = |rule: TicketRuleInput| rule.checked(&fields()).is_ok();
        assert!(is_fine(rule(RuleTrigger::Created)));
        assert!(!is_fine(rule(RuleTrigger::Silent)));
        let mut silent = rule(RuleTrigger::Silent);
        silent.after_hours = Some(24);
        assert!(is_fine(silent));
        let mut idle = rule(RuleTrigger::Created);
        idle.actions.clear();
        assert!(!is_fine(idle));
        let mut wrong_word = rule(RuleTrigger::Created);
        wrong_word.actions = vec![RuleAction::Note {
            text: "{password}".to_owned(),
        }];
        assert!(!is_fine(wrong_word));
    }

    #[test]
    fn conditions_are_those_of_lists_without_me() {
        let with = |condition| {
            let mut rule = rule(RuleTrigger::Created);
            rule.conditions = vec![condition];
            rule.checked(&fields()).is_ok()
        };
        assert!(with(condition("status_group", "open")));
        assert!(!with(condition("status_group", "sideways")));
        assert!(!with(condition("assignees", "me")));
        assert!(!with(condition("no_such_field", "x")));
    }

    #[test]
    fn a_change_starts_only_the_rules_that_watch_it() {
        let mut rule = rule(RuleTrigger::Changed);
        let starts =
            |rule: &TicketRuleInput, changed: &[_]| rule.starts_with(RuleTrigger::Changed, changed);
        assert!(starts(&rule, &[]));
        rule.changed_fields = vec![RuleField::Status, RuleField::Team];
        assert!(starts(&rule, &[RuleField::Team]));
        assert!(!starts(&rule, &[RuleField::Priority]));
        assert!(!rule.starts_with(RuleTrigger::Created, &[RuleField::Team]));
        rule.is_active = false;
        assert!(!starts(&rule, &[RuleField::Team]));
    }
}
