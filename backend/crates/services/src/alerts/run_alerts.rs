//! Looking for what people have to be told.

use std::collections::BTreeSet;

use chrono::Utc;
use domain::alerts::{
    AlertEvent, AlertFact, AlertPause, AlertRecipients, AlertRule, NewAlert, NextStep, OpenAlert,
    closest_rule, isp_payment_facts, live_alerts, next_step, ticket_fact_alerts,
};
use sqlx::PgConnection;

use crate::{AppContext, ServiceResult};

/// Raises new alerts, closes those that are not true any more, and tells people
/// where it is time. Runs on a timer, so there is nobody whose permission could
/// be checked.
///
/// Safe to run as often as you like. Emails are only written down here, and
/// [`send_alert_emails`](super::send_alert_emails) sends them.
pub async fn run_alerts(ctx: &AppContext) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    if !db::alerts::try_lock(&mut tx).await? {
        return Ok(());
    }
    let rules = db::alert_rules::list(&mut tx).await?;
    let pauses = db::alert_pauses::list_running(&mut tx).await?;
    raise_and_close(&mut tx, &rules).await?;
    for alert in db::alerts::list_open(&mut tx).await? {
        tell(&mut tx, &rules, &pauses, &alert).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Compares the dates in the records, the status of links and the tickets with the
/// alerts that are open.
async fn raise_and_close(conn: &mut PgConnection, rules: &[AlertRule]) -> ServiceResult<()> {
    let mut facts = db::alert_facts::late_installations(conn).await?;
    facts.extend(db::alert_facts::ending_dates(conn).await?);
    facts.extend(db::alert_facts::open_invoices(conn).await?);
    facts.extend(due_isp_payments(conn, rules).await?);

    let mut alerts: Vec<NewAlert> = facts
        .iter()
        .filter_map(|fact| {
            let rule = closest_rule(rules, fact.event, fact.target)?;
            fact.apply(&rule.rule)
        })
        .collect();
    let links = db::live_links::list(conn).await?;
    alerts.extend(live_alerts(&links, rules, Utc::now()));

    let tickets = db::ticket_alert_facts::list_urgent(conn).await?;
    alerts.extend(ticket_fact_alerts(&tickets, rules, Utc::now()));

    for alert in &alerts {
        db::alerts::open(conn, alert).await?;
    }
    let true_keys: Vec<_> = alerts.into_iter().map(|alert| alert.key).collect();
    // Events that nothing reports yet have no alerts to close.
    let checked_here: Vec<_> = AlertEvent::ALL
        .into_iter()
        .filter(|event| event.info().waits_for.is_none() && !event.info().is_personal)
        .collect();
    db::alerts::close_others(conn, &checked_here, &true_keys).await?;
    let personal: Vec<_> = AlertEvent::ALL
        .into_iter()
        .filter(|event| event.info().is_personal)
        .collect();
    db::alerts::close_read(conn, &personal).await?;
    Ok(())
}

/// Works out which ISPs have to be paid soon. Looks as far ahead as the earliest
/// warning that a rule asks for, and not at all if every rule is off.
async fn due_isp_payments(
    conn: &mut PgConnection,
    rules: &[AlertRule],
) -> ServiceResult<Vec<AlertFact>> {
    let days_ahead = rules
        .iter()
        .filter(|rule| rule.event == AlertEvent::IspPaymentDue && rule.rule.is_on)
        .map(|rule| rule.rule.conditions.days_before.iter().copied().max())
        .max();
    let Some(days_ahead) = days_ahead else {
        return Ok(Vec::new());
    };
    let costs = db::isp_costs::list(conn, None).await?;
    let categories = db::tax_categories::list(conn).await?;
    Ok(isp_payment_facts(
        &costs,
        &categories,
        days_ahead.unwrap_or(0),
    ))
}

/// Tells people about an open alert, if it is time.
async fn tell(
    conn: &mut PgConnection,
    rules: &[AlertRule],
    pauses: &[AlertPause],
    alert: &OpenAlert,
) -> ServiceResult<()> {
    let Some(rule) = closest_rule(rules, alert.event, alert.target) else {
        return Ok(());
    };
    let rule = &rule.rule;
    let is_paused = pauses
        .iter()
        .any(|pause| alert.target.owners().any(|owner| owner == pause.owner));
    let step = next_step(alert, rule, is_paused);
    let recipients = match (step, &rule.escalation) {
        (NextStep::Wait, _) => return Ok(()),
        (NextStep::Escalate, Some(escalation)) => &escalation.recipients,
        _ => &rule.recipients,
    };
    let by_email = rule.by_email && step != NextStep::Skip;
    notify(conn, alert, recipients, rule.on_screen, by_email).await?;
    db::alerts::mark_sent(conn, alert.id, step == NextStep::Escalate).await?;
    Ok(())
}

/// Puts an alert on screens and writes its emails down.
async fn notify(
    conn: &mut PgConnection,
    alert: &OpenAlert,
    recipients: &AlertRecipients,
    on_screen: bool,
    by_email: bool,
) -> ServiceResult<()> {
    let staff =
        db::alert_recipients::staff(conn, recipients, alert.ticket_id, &alert.user_ids).await?;
    if on_screen {
        let ids: Vec<_> = staff.iter().map(|person| person.id).collect();
        db::alerts::show_to(conn, alert.id, &ids).await?;
    }
    if by_email {
        let customers =
            db::alert_recipients::customer_emails(conn, recipients, alert.target, alert.invoice_id)
                .await?;
        // One email each, even for someone who is named twice.
        let addresses: BTreeSet<String> = staff
            .into_iter()
            .map(|person| person.email)
            .chain(customers)
            .chain(recipients.emails.iter().cloned())
            .collect();
        let addresses: Vec<_> = addresses.into_iter().collect();
        db::alert_emails::insert(conn, alert.id, &addresses).await?;
        db::mail_logs::copy_alert_emails(conn, alert.id).await?;
    }
    Ok(())
}
