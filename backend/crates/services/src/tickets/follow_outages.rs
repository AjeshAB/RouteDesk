//! Tickets for links that monitoring finds down.

use db::{ticket_outages::LinkOutage, tickets::NewTicket};
use domain::{
    alerts::AlertTarget,
    ticket_rules::RuleTrigger,
    tickets::{TicketEntryInput, TicketInput, TicketOptions, TicketType},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{follow_link::active_team, settle_ticket::settle_ticket, shared::type_of};
use crate::{AppContext, ServiceResult, shared::Author, ticket_settings::load_options};

/// Raises a ticket for every link that has been down for a while, and writes in
/// open tickets when their link goes down or works again.
///
/// A link gets one ticket for each outage, and none while it has an open one. A
/// link whose alerts are paused gets none: somebody is working on it.
pub(super) async fn follow_outages(ctx: &AppContext) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    let options = load_options(&mut conn).await?;
    let settings = &options.settings.input;
    let Some(type_id) = settings.link_down_type_id else {
        return Ok(());
    };
    let ticket_type = type_of(&options, type_id)?;
    if !ticket_type.input.is_active {
        return Ok(());
    }

    for news in db::ticket_outages::list_news(&mut conn, type_id).await? {
        let text = match news.down_since {
            Some(_) => format!(
                "Monitoring: the link has not answered since {}.",
                news.local_time
            ),
            None => format!(
                "Monitoring: the link works again since {}.",
                news.local_time
            ),
        };
        let mut tx = ctx.pool.begin().await?;
        let id = news.ticket_id;
        db::tickets::lock(&mut tx, id).await?;
        let (author, note) = (Author::ROUTEDESK.of_entry(), TicketEntryInput::note(text));
        db::ticket_entries::insert(&mut tx, Uuid::now_v7(), id, author, &note).await?;
        db::ticket_outages::set_link_down_since(&mut tx, id, news.down_since).await?;
        db::tickets::touch(&mut tx, id).await?;
        tx.commit().await?;
    }

    let pauses = db::alert_pauses::list_running(&mut conn).await?;
    let minutes = settings.link_down_minutes;
    for outage in db::ticket_outages::list_without_ticket(&mut conn, type_id, minutes).await? {
        let Some(link) = db::links::find(&mut conn, outage.link_id, None).await? else {
            continue;
        };
        let target = AlertTarget {
            project_id: Some(link.project_id),
            location_id: Some(link.location_id),
            link_id: Some(link.id),
        };
        let is_paused = pauses
            .iter()
            .any(|pause| target.owners().any(|owner| owner == pause.owner));
        if is_paused {
            continue;
        }
        let input = TicketInput {
            subject: format!("Link down: {} at {}", link.isp_name, link.location_name),
            description: Some(format!(
                "The link has not answered since {}. Monitoring raised this ticket.",
                outage.local_since
            )),
            type_id,
            priority_id: ticket_type.input.default_priority_id,
            team_id: active_team(&mut conn, ticket_type.input.default_team_id).await?,
            project_id: target.project_id,
            location_id: target.location_id,
            link_id: target.link_id,
            is_for_customer: ticket_type.input.is_for_customers,
            details: Default::default(),
        };
        let mut tx = ctx.pool.begin().await?;
        raise(&mut tx, &options, ticket_type, &input, &outage).await?;
        tx.commit().await?;
    }
    Ok(())
}

/// Raises the ticket for one outage.
async fn raise(
    conn: &mut PgConnection,
    options: &TicketOptions,
    ticket_type: &TicketType,
    input: &TicketInput,
    outage: &LinkOutage,
) -> ServiceResult<()> {
    let id = Uuid::now_v7();
    let new = NewTicket {
        id,
        status_id: options.starting_status(ticket_type),
        created_by: None,
        follows_link: false,
        awaits_reply: false,
        email_addresses: Vec::new(),
        sender: None,
    };
    db::tickets::insert(conn, new, input).await?;
    db::ticket_outages::set_link_down_since(conn, id, Some(outage.since)).await?;
    settle_ticket(conn, Author::ROUTEDESK, RuleTrigger::Created, None, id).await?;
    Ok(())
}
