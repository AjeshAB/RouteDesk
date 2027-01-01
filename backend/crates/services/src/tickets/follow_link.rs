//! Keeping the ticket of a new connection in step with its link.

use db::tickets::NewTicket;
use domain::{
    access::Actor,
    links::{Link, Stage},
    ticket_rules::RuleTrigger,
    tickets::{FollowStep, StatusGroup, TicketInput, TicketOptions},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    settle_ticket::settle_ticket,
    shared::{load_ticket_to_change, type_of},
};
use crate::{ServiceResult, ticket_settings::load_options};

/// Raises the ticket for a link that was just requested, as part of adding the
/// link. Needs no permission for tickets: the settings decide that new links
/// get one. Does nothing if they name no type for it, or one that is off.
pub(crate) async fn raise_for_link(
    conn: &mut PgConnection,
    actor: &Actor,
    link: &Link,
) -> ServiceResult<()> {
    let options = load_options(conn).await?;
    let Some(type_id) = options.settings.input.connection_type_id else {
        return Ok(());
    };
    let ticket_type = type_of(&options, type_id)?;
    if !ticket_type.input.is_active {
        return Ok(());
    }
    let team_id = match team_at(conn, &options, link.stage).await? {
        Some(team_id) => Some(team_id),
        None => active_team(conn, ticket_type.input.default_team_id).await?,
    };
    let input = TicketInput {
        subject: format!(
            "New connection at {}: {}",
            link.location_name, link.isp_name
        ),
        description: None,
        type_id,
        priority_id: ticket_type.input.default_priority_id,
        team_id,
        project_id: Some(link.project_id),
        location_id: Some(link.location_id),
        link_id: Some(link.id),
        is_for_customer: ticket_type.input.is_for_customers,
        details: Default::default(),
    };
    let id = Uuid::now_v7();
    let new = NewTicket {
        id,
        status_id: options.starting_status(ticket_type),
        created_by: Some(actor.user_id),
        follows_link: true,
        awaits_reply: false,
        email_addresses: Vec::new(),
        sender: None,
    };
    db::tickets::insert(conn, new, &input).await?;
    settle_ticket(conn, actor, RuleTrigger::Created, None, id).await?;
    Ok(())
}

/// Passes the tickets that follow a link to the team of its new stage, closes
/// them once it is live or given up, and opens the last one again if the work
/// starts again. Part of moving the link, so the two cannot disagree.
pub(crate) async fn follow_link(
    conn: &mut PgConnection,
    actor: &Actor,
    link_id: Uuid,
    from: Stage,
    to: Stage,
) -> ServiceResult<()> {
    let step = FollowStep::of(from, to);
    let ids = db::tickets::list_following(conn, link_id).await?;
    if step == FollowStep::Ignored || ids.is_empty() {
        return Ok(());
    }
    let options = load_options(conn).await?;
    let team_id = team_at(conn, &options, to).await?;
    let mut tickets = Vec::new();
    for id in ids {
        tickets.push(load_ticket_to_change(conn, actor, id).await?);
    }
    let is_open = |group| group != StatusGroup::Resolved;
    let has_open = tickets.iter().any(|ticket| is_open(ticket.status_group));
    for (index, before) in tickets.iter().enumerate() {
        let reopens = step == FollowStep::StartsAgain && !has_open && index == 0;
        if !is_open(before.status_group) && !reopens {
            continue;
        }
        let ticket_type = type_of(&options, before.type_id)?;
        let status_id = match step {
            FollowStep::Ends => Some(options.closing_status(ticket_type)?),
            _ if reopens => Some(options.reopening_status(ticket_type)),
            _ => None,
        };
        if let Some(status_id) = status_id {
            db::tickets::set_status(conn, before.id, status_id, &before.details).await?;
        }
        if let Some(team_id) = team_id.filter(|id| before.team_id != Some(*id)) {
            db::tickets::set_team(conn, before.id, team_id).await?;
            db::ticket_assignees::keep_team_members(conn, before.id).await?;
        }
        settle_ticket(conn, actor, RuleTrigger::Changed, Some(before), before.id).await?;
    }
    Ok(())
}

/// The team for a stage, unless it is switched off.
async fn team_at(
    conn: &mut PgConnection,
    options: &TicketOptions,
    stage: Stage,
) -> ServiceResult<Option<Uuid>> {
    active_team(conn, options.settings.input.team_at(stage)).await
}

/// The same team, unless it is switched off.
pub(crate) async fn active_team(
    conn: &mut PgConnection,
    team_id: Option<Uuid>,
) -> ServiceResult<Option<Uuid>> {
    let Some(id) = team_id else {
        return Ok(None);
    };
    let team = db::teams::find(conn, id).await?;
    Ok(team.filter(|team| team.is_active).map(|team| team.id))
}
