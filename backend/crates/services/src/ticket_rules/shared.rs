//! Helpers for the services of ticket rules.

use domain::{
    fields::RecordKind,
    shared::{DomainError, Validator},
    ticket_rules::{RuleAction, TicketRule, TicketRuleInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceError, ServiceResult,
    shared::{explain_constraint, load_fields},
    tickets::{active_team, load_ticket_fields},
};

/// Loads one rule.
pub(super) async fn load_ticket_rule(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<TicketRule> {
    let found = db::ticket_rules::list(conn).await?;
    let found = found.into_iter().find(|item| item.id == id);
    Ok(found.ok_or(DomainError::NotFound("The rule"))?)
}

/// Cleans and checks input, including everything that it refers to.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: TicketRuleInput,
) -> ServiceResult<TicketRuleInput> {
    let input = input.checked(&load_ticket_fields(conn).await?)?;
    for action in &input.actions {
        check_action(conn, action).await?;
    }
    Ok(input)
}

/// Checks that whatever an action uses is in use.
async fn check_action(conn: &mut PgConnection, action: &RuleAction) -> ServiceResult<()> {
    let is_fine = match action {
        RuleAction::Priority { priority_id } => {
            let priorities = db::ticket_priorities::list(conn).await?;
            priorities
                .iter()
                .any(|item| item.id == *priority_id && item.input.is_active)
        }
        RuleAction::Status { status_id } => {
            let statuses = db::ticket_statuses::list(conn).await?;
            statuses
                .iter()
                .any(|item| item.id == *status_id && item.input.is_active)
        }
        RuleAction::Team { team_id } => active_team(conn, Some(*team_id)).await?.is_some(),
        RuleAction::Assign { user_ids } => are_staff(conn, user_ids).await?,
        RuleAction::Reply { saved_reply_id } => {
            let replies = db::saved_replies::list(conn).await?;
            replies.iter().any(|item| item.id == *saved_reply_id)
        }
        RuleAction::Notify {
            leads_of, user_ids, ..
        } => {
            let has_team = leads_of.is_none() || active_team(conn, *leads_of).await?.is_some();
            has_team && are_staff(conn, user_ids).await?
        }
        RuleAction::Details { details } => {
            let fields = load_fields(conn, RecordKind::Ticket).await?;
            let mut validator = Validator::default();
            details.clone().checked(&fields, &mut validator)?;
            validator.finish().is_ok()
        }
        RuleAction::AddTags { .. } | RuleAction::Note { .. } => true,
    };
    if is_fine {
        return Ok(());
    }
    Err(DomainError::field("actions", "Choose one of the options for every action.").into())
}

/// Whether all of these people can see tickets.
async fn are_staff(conn: &mut PgConnection, user_ids: &[Uuid]) -> ServiceResult<bool> {
    let candidates = db::ticket_assignees::list_candidates(conn, None).await?;
    Ok(user_ids
        .iter()
        .all(|id| candidates.iter().any(|person| person.id == *id)))
}

/// Explains a failed write when there is such a rule already.
pub(super) fn explain_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "ticket_rules_name_unique",
        DomainError::field("name", "This name is in use already."),
    )
}
