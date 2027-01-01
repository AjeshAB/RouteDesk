//! Carrying out what a rule says.

use domain::{
    fields::{Details, RecordKind},
    saved_replies::write_for_ticket,
    shared::{DomainError, Validator},
    teams::TeamPosition,
    ticket_rules::RuleAction,
    tickets::{StatusChange, TicketEntryInput, checked_tags},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    follow_link::active_team, move_status::move_status, settle_ticket::find,
    shared::record_ticket_change, tell_staff,
};
use crate::{
    ServiceResult,
    shared::{Author, load_fields},
    ticket_emails::email_customer,
    ticket_settings::load_options,
};

/// What customers read in place of the name of whoever writes a prepared reply.
const SUPPORT: &str = "Support";

/// Does one thing that a rule says, and records it under the rule's name.
///
/// What the action refers to may have been switched off since the rule was
/// written, so everything is checked again.
pub(super) async fn apply_action(
    conn: &mut PgConnection,
    author: Author<'_>,
    ticket_id: Uuid,
    action: &RuleAction,
) -> ServiceResult<()> {
    let before = find(conn, ticket_id).await?;
    match action {
        RuleAction::Priority { priority_id } => {
            let options = load_options(conn).await?;
            let is_in_use = options
                .priorities
                .iter()
                .any(|item| item.id == *priority_id && item.input.is_active);
            if !is_in_use {
                return Err(gone("priority"));
            }
            let mut input = before.to_input();
            input.priority_id = *priority_id;
            db::tickets::update(conn, ticket_id, &input).await?;
        }
        RuleAction::Team { team_id } => {
            let Some(team_id) = active_team(conn, Some(*team_id)).await? else {
                return Err(gone("team"));
            };
            if before.team_id != Some(team_id) {
                db::tickets::set_team(conn, ticket_id, team_id).await?;
                db::ticket_assignees::keep_team_members(conn, ticket_id).await?;
            }
        }
        RuleAction::Assign { user_ids } => {
            let candidates = db::ticket_assignees::list_candidates(conn, None).await?;
            let user_ids: Vec<_> = user_ids
                .iter()
                .copied()
                .filter(|id| candidates.iter().any(|person| person.id == *id))
                .collect();
            if user_ids.is_empty() {
                return Err(gone("person"));
            }
            db::ticket_assignees::replace(conn, ticket_id, &user_ids).await?;
            db::tickets::touch(conn, ticket_id).await?;
        }
        RuleAction::Status { status_id } => {
            if before.status_id != *status_id {
                let options = load_options(conn).await?;
                let change = StatusChange {
                    from_status_id: before.status_id,
                    to_status_id: *status_id,
                    // Some statuses insist on a reason. The rule is the reason.
                    note: options
                        .statuses
                        .iter()
                        .any(|status| status.id == *status_id && status.input.requires_note)
                        .then(|| "Moved by a rule.".to_owned()),
                    details: Details::default(),
                };
                move_status(conn, author, &options, &before, change).await?;
            }
        }
        RuleAction::Details { details } => {
            let fields = load_fields(conn, RecordKind::Ticket).await?;
            let mut validator = Validator::default();
            let mut input = before.to_input();
            input.details = input
                .details
                .merged(details.clone())
                .checked(&fields, &mut validator)?;
            validator.finish()?;
            db::tickets::update(conn, ticket_id, &input).await?;
        }
        RuleAction::AddTags { tags } => {
            let known = db::tickets::list_tags(conn).await?;
            let all: Vec<_> = before.tags.iter().chain(tags).cloned().collect();
            db::tickets::set_tags(conn, ticket_id, &checked_tags(&all, &known)?).await?;
        }
        RuleAction::Note { text } => {
            let note = TicketEntryInput::note(write_for_ticket(text, &before, SUPPORT));
            write_entry(conn, author, ticket_id, note).await?;
        }
        RuleAction::Reply { saved_reply_id } => {
            if !before.can_be_answered() {
                return Err(DomainError::Conflict(
                    "A reply would reach nobody, so none was written.".to_owned(),
                )
                .into());
            }
            let replies = db::saved_replies::list(conn).await?;
            let reply = replies
                .iter()
                .find(|reply| reply.id == *saved_reply_id)
                .ok_or_else(|| gone("saved reply"))?;
            let text = write_for_ticket(&reply.input.body, &before, SUPPORT);
            // The customer still waits: nobody has looked at the ticket yet.
            let entry_id = write_entry(
                conn,
                author,
                ticket_id,
                TicketEntryInput::reply(text.clone()),
            )
            .await?;
            email_customer::about_reply(conn, &before, entry_id, &text).await?;
        }
        RuleAction::Notify {
            leads_of,
            assignees,
            user_ids,
            text,
        } => {
            let mut told = user_ids.clone();
            if let Some(team_id) = leads_of {
                let members = db::teams::list_members(conn, *team_id).await?;
                told.extend(
                    members
                        .iter()
                        .filter(|member| member.position == TeamPosition::Lead)
                        .map(|member| member.user_id),
                );
            }
            if *assignees {
                told.extend(before.assignees.iter().map(|person| person.id));
            }
            let text = write_for_ticket(text, &before, SUPPORT);
            let mut people = db::ticket_assignees::list_candidates(conn, None).await?;
            people.retain(|person| told.contains(&person.id));
            // A team can be without a lead for a while. That is no mistake of the rule.
            if people.is_empty() {
                return Ok(());
            }
            let names: Vec<_> = people.iter().map(|it| it.full_name.as_str()).collect();
            let note = TicketEntryInput::note(format!("Told {}: {text}", names.join(", ")));
            let told = people.iter().map(|person| person.id).collect();
            tell_staff::in_words(conn, author, ticket_id, told, &text).await?;
            write_entry(conn, author, ticket_id, note).await?;
        }
    }
    let after = find(conn, ticket_id).await?;
    record_ticket_change(conn, author, Some(&before), Some(&after)).await?;
    tell_staff::about_change(conn, author, Some(&before), &after).await?;
    email_customer::about_change(conn, Some(&before), &after).await
}

/// Writes in the timeline under the rule's name.
async fn write_entry(
    conn: &mut PgConnection,
    author: Author<'_>,
    ticket_id: Uuid,
    entry: TicketEntryInput,
) -> ServiceResult<Uuid> {
    let entry = entry.checked(None)?;
    let id = Uuid::now_v7();
    let author = author.of_entry();
    db::ticket_entries::insert(conn, id, ticket_id, author, &entry).await?;
    db::tickets::touch(conn, ticket_id).await?;
    Ok(id)
}

/// Says that something a rule refers to cannot be used any more.
fn gone(what: &str) -> crate::ServiceError {
    DomainError::Conflict(format!(
        "Its {what} is not in use any more. Choose another one in the rule."
    ))
    .into()
}
