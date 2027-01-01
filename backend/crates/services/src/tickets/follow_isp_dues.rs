//! Tickets for payments to ISPs that fall due.

use db::{ticket_isp_dues::NewPayment, tickets::NewTicket};
use domain::{
    isp_payments::{IspDue, list_dues},
    shared::add_days,
    ticket_rules::RuleTrigger,
    tickets::{
        PaymentStep, TicketEntryInput, TicketInput, TicketOptions, TicketType, payment_steps,
    },
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{follow_link::active_team, settle_ticket::settle_ticket, shared::type_of};
use crate::{
    AppContext, ServiceResult,
    shared::{Author, company_day},
    ticket_settings::load_options,
};

/// Raises a ticket for every link, location or project for which an ISP has to be
/// paid soon, writes later payments into the one that is open, and closes it once
/// all of them are recorded.
///
/// Amounts stay out of the tickets: whoever sees a ticket may not see what we pay.
pub(super) async fn follow_isp_dues(ctx: &AppContext) -> ServiceResult<()> {
    let mut conn = ctx.pool.acquire().await?;
    let options = load_options(&mut conn).await?;
    let settings = &options.settings.input;
    let Some(type_id) = settings.payment_type_id else {
        return Ok(());
    };
    let ticket_type = type_of(&options, type_id)?;
    if !ticket_type.input.is_active {
        return Ok(());
    }

    let known = db::ticket_isp_dues::list(&mut conn).await?;
    let costs = db::isp_costs::list(&mut conn, None).await?;
    let categories = db::tax_categories::list(&mut conn).await?;
    let since = db::ticket_settings::payment_tickets_since(&mut conn).await?;
    let today = company_day(&mut conn).await?.today;
    let until = add_days(today, i64::from(settings.payment_days));
    // Payments that have a ticket may lie further ahead, if the setting was larger
    // when it was raised.
    let furthest = known.iter().map(|payment| payment.due_on).max();
    let dues = list_dues(
        &costs,
        &categories,
        today,
        furthest.map_or(until, |day| day.max(until)),
    );

    for step in payment_steps(&dues, &known, since, until) {
        let mut tx = ctx.pool.begin().await?;
        match step {
            PaymentStep::Raise(dues) => raise(&mut tx, &options, ticket_type, &dues).await?,
            PaymentStep::Add(ticket_id, dues) => {
                db::tickets::lock(&mut tx, ticket_id).await?;
                let text = format!("Another payment falls due:\n\n{}", describe(&dues));
                write_note(&mut tx, ticket_id, text).await?;
                remember(&mut tx, ticket_id, &dues).await?;
                db::tickets::touch(&mut tx, ticket_id).await?;
            }
            PaymentStep::Settled { ticket_id, is_open } => {
                if is_open {
                    close(&mut tx, &options, ticket_id).await?;
                }
                db::ticket_isp_dues::delete_of_ticket(&mut tx, ticket_id).await?;
            }
        }
        tx.commit().await?;
    }
    Ok(())
}

/// Raises a ticket for payments of one place.
async fn raise(
    conn: &mut PgConnection,
    options: &TicketOptions,
    ticket_type: &TicketType,
    dues: &[&IspDue],
) -> ServiceResult<()> {
    let first = dues[0];
    let place = first.location_name.as_ref().unwrap_or(&first.project_name);
    let whom = first.isp_name.as_deref().unwrap_or("Payment");
    let input = TicketInput {
        subject: format!(
            "ISP payment due on {}: {whom} at {place}",
            first.due_on.format("%-d %b %Y")
        ),
        description: Some(format!(
            "{}\n\nThe amounts are under ISP payments. This ticket closes by itself once the \
             payments are recorded there.",
            describe(dues)
        )),
        type_id: ticket_type.id,
        priority_id: ticket_type.input.default_priority_id,
        team_id: active_team(conn, ticket_type.input.default_team_id).await?,
        project_id: Some(first.project_id),
        location_id: first.location_id,
        link_id: first.link_id,
        // What we pay is none of the customer's business, whatever the type says.
        is_for_customer: false,
        details: Default::default(),
    };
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
    db::tickets::insert(conn, new, &input).await?;
    remember(conn, id, dues).await?;
    settle_ticket(conn, Author::ROUTEDESK, RuleTrigger::Created, None, id).await?;
    Ok(())
}

/// Closes a ticket whose payments were all recorded. Somebody may have changed its
/// type to one that has no status for the end, and then only the note is left.
async fn close(
    conn: &mut PgConnection,
    options: &TicketOptions,
    ticket_id: Uuid,
) -> ServiceResult<()> {
    db::tickets::lock(conn, ticket_id).await?;
    let Some(before) = db::tickets::find(conn, ticket_id).await? else {
        return Ok(());
    };
    if before.resolved_at.is_some() {
        return Ok(());
    }
    let text = "The payments in this ticket are recorded, or not due any more.";
    write_note(conn, ticket_id, text.to_owned()).await?;
    if let Ok(status_id) = options.closing_status(type_of(options, before.type_id)?) {
        db::tickets::set_status(conn, ticket_id, status_id, &before.details).await?;
    }
    let changed = RuleTrigger::Changed;
    settle_ticket(conn, Author::ROUTEDESK, changed, Some(&before), ticket_id).await?;
    Ok(())
}

async fn write_note(conn: &mut PgConnection, ticket_id: Uuid, text: String) -> ServiceResult<()> {
    let (author, note) = (Author::ROUTEDESK.of_entry(), TicketEntryInput::note(text));
    db::ticket_entries::insert(conn, Uuid::now_v7(), ticket_id, author, &note).await?;
    Ok(())
}

async fn remember(conn: &mut PgConnection, ticket_id: Uuid, dues: &[&IspDue]) -> ServiceResult<()> {
    for due in dues {
        let payment = NewPayment {
            charge_id: due.charge_id,
            period_start: due.period_start,
            period_end: due.period_end,
            due_on: due.due_on,
        };
        db::ticket_isp_dues::insert(conn, ticket_id, payment).await?;
    }
    Ok(())
}

/// Lists payments in words, one in each line.
fn describe(dues: &[&IspDue]) -> String {
    let lines: Vec<_> = dues
        .iter()
        .map(|due| {
            let day = |day: chrono::NaiveDate| day.format("%-d %b %Y").to_string();
            format!(
                "{}, {} to {}, due on {}",
                due.description,
                day(due.period_start),
                day(due.period_end),
                day(due.due_on)
            )
        })
        .collect();
    lines.join("\n")
}
