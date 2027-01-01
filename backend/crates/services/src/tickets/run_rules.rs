//! Letting rules act on a ticket.

use domain::{
    shared::DomainError,
    ticket_rules::{TicketRule, TicketRuleInput},
    tickets::{TicketEntryInput, TicketFields, TicketViewer},
};
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

use super::{rule_actions::apply_action, search_scope::load_ticket_fields};
use crate::{ServiceError, ServiceResult, shared::Author};

/// Lets every rule act that `starts` picks, in their order. Returns whether any
/// did something. Nothing that a rule does starts another one.
pub(super) async fn run_rules(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    starts: impl Fn(&TicketRuleInput) -> bool,
) -> ServiceResult<bool> {
    let mut rules = db::ticket_rules::list(conn).await?;
    rules.retain(|rule| starts(&rule.input));
    if rules.is_empty() {
        return Ok(false);
    }
    let fields = load_ticket_fields(conn).await?;
    let mut has_acted = false;
    for rule in &rules {
        has_acted |= run_rule(conn, &fields, rule, ticket_id).await?;
    }
    Ok(has_acted)
}

/// Lets one rule act, if the ticket meets its conditions. Returns whether it did.
///
/// What cannot be done is written in the timeline, and the rest still happens. A
/// rule that no longer fits must never stop a person from working.
pub(super) async fn run_rule(
    conn: &mut PgConnection,
    fields: &TicketFields,
    rule: &TicketRule,
    ticket_id: Uuid,
) -> ServiceResult<bool> {
    let offset = db::work_calendars::office_utc_offset(conn).await?;
    let filter = match rule.input.filter(fields, &TicketViewer::nobody(offset)) {
        Ok(filter) => filter,
        Err(error) => {
            explain_failure(conn, fields, rule, ticket_id, &error).await?;
            return Ok(false);
        }
    };
    if !db::ticket_search::matches(conn, &filter, ticket_id).await? {
        return Ok(false);
    }
    for action in &rule.input.actions {
        // A part of the transaction that can be taken back on its own.
        let mut part = conn.begin().await?;
        match apply_action(&mut part, Author::rule(&rule.input.name), ticket_id, action).await {
            Ok(()) => part.commit().await?,
            Err(ServiceError::Domain(error)) => {
                part.rollback().await?;
                explain_failure(conn, fields, rule, ticket_id, &error).await?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(true)
}

/// Writes in the timeline what a rule could not do.
async fn explain_failure(
    conn: &mut PgConnection,
    fields: &TicketFields,
    rule: &TicketRule,
    ticket_id: Uuid,
    error: &DomainError,
) -> ServiceResult<()> {
    let reason = match error {
        // A problem with a detail only makes sense with the name of the detail.
        DomainError::Validation(problems) => problems
            .iter()
            .map(|(key, problem)| match fields.find_detail(key) {
                Some(field) => format!("{}: {problem}", field.label),
                None => problem.clone(),
            })
            .collect::<Vec<_>>()
            .join(" "),
        other => other.to_string(),
    };
    let note = TicketEntryInput::note(format!("This rule could not do everything. {reason}"));
    let author = Author::rule(&rule.input.name).of_entry();
    db::ticket_entries::insert(conn, Uuid::now_v7(), ticket_id, author, &note).await?;
    Ok(())
}
