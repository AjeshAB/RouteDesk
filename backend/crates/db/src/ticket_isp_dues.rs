//! The `ticket_isp_dues` table: payments to ISPs, and the ticket about each.

use chrono::NaiveDate;
use domain::tickets::PaymentInTicket;
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists every payment that has a ticket. `is_open` is whether that ticket still is.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<PaymentInTicket>> {
    sqlx::query_as!(
        PaymentInTicket,
        r#"SELECT ticket_id, charge_id, period_start, period_end, due_on,
                  tickets.resolved_at IS NULL AS "is_open!",
                  tickets.project_id, tickets.location_id, tickets.link_id
           FROM ticket_isp_dues JOIN tickets ON tickets.id = ticket_id
           ORDER BY tickets.created_at, ticket_id, due_on"#
    )
    .fetch_all(conn)
    .await
}

/// A payment that gets a ticket.
#[derive(Debug, Clone, Copy)]
pub struct NewPayment {
    /// The cost.
    pub charge_id: Uuid,
    /// First day that is paid for.
    pub period_start: NaiveDate,
    /// Last day that is paid for.
    pub period_end: NaiveDate,
    /// Day by which to pay.
    pub due_on: NaiveDate,
}

/// Notes that a ticket is about a payment.
pub async fn insert(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    payment: NewPayment,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_isp_dues (ticket_id, charge_id, period_start, period_end, due_on)
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
        ticket_id,
        payment.charge_id,
        payment.period_start,
        payment.period_end,
        payment.due_on
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Forgets the payments of a ticket, because they were made. If one is rejected
/// later, it gets a new ticket.
pub async fn delete_of_ticket(conn: &mut PgConnection, ticket_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM ticket_isp_dues WHERE ticket_id = $1",
        ticket_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
