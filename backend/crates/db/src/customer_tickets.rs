//! The `tickets` and `ticket_entries` tables as customers see them.
//!
//! Every query takes the customer's user id and leaves out tickets that are not
//! marked for them or belong to a project that is not theirs.

use domain::{
    fields::Details,
    shared::PageRequest,
    tickets::{CustomerReply, CustomerTicket, StatusGroup, reopens_until},
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// Which tickets to list.
#[derive(Debug, Default)]
pub struct CustomerTicketFilter {
    /// Part of a code, subject or location.
    pub search: Option<String>,
    /// Only those whose status means this.
    pub group: Option<StatusGroup>,
    /// Only those about this link.
    pub link_id: Option<Uuid>,
    /// Only those about this location.
    pub location_id: Option<Uuid>,
}

/// Lists the tickets of a customer, newest first, and counts them.
pub async fn list(
    conn: &mut PgConnection,
    user_id: Uuid,
    filter: &CustomerTicketFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<CustomerTicket>, i64)> {
    select(conn, user_id, None, filter, page).await
}

/// Loads one ticket of a customer.
pub async fn find(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<CustomerTicket>> {
    let filter = CustomerTicketFilter::default();
    let page = PageRequest::new(None, None);
    let (mut tickets, _) = select(conn, user_id, Some(id), &filter, page).await?;
    Ok(tickets.pop())
}

async fn select(
    conn: &mut PgConnection,
    user_id: Uuid,
    id: Option<Uuid>,
    filter: &CustomerTicketFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<CustomerTicket>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT tickets.id, tickets.code, tickets.subject, tickets.description,
                  types.name AS type_name, types.icon AS type_icon,
                  coalesce(statuses.customer_name, statuses.name) AS "status_name!",
                  statuses.colour AS status_colour, statuses.status_group,
                  projects.name AS project_name,
                  tickets.location_id, locations.name AS "location_name?",
                  tickets.link_id, links.code AS "link_code?",
                  tickets.details AS "details: Json<Details>",
                  coalesce((SELECT NOT is_from_customer FROM ticket_entries
                            WHERE ticket_id = tickets.id AND is_public
                            ORDER BY created_at DESC, id DESC LIMIT 1), FALSE) AS "is_answered!",
                  targets.id AS "merged_into_id?", targets.code AS "merged_into_code?",
                  settings.reopen_days,
                  tickets.created_at, tickets.updated_at, tickets.resolved_at,
                  count(*) OVER () AS "total!"
           FROM tickets
           JOIN user_projects ON user_projects.project_id = tickets.project_id
                             AND user_projects.user_id = $1
           JOIN projects ON projects.id = tickets.project_id
           JOIN ticket_types AS types ON types.id = tickets.type_id
           JOIN ticket_statuses AS statuses ON statuses.id = tickets.status_id
           CROSS JOIN ticket_settings AS settings
           LEFT JOIN locations ON locations.id = tickets.location_id
           LEFT JOIN links ON links.id = tickets.link_id
           LEFT JOIN tickets AS targets ON targets.id = tickets.merged_into_id
           WHERE tickets.is_for_customer
             AND ($2::uuid IS NULL OR tickets.id = $2)
             AND ($3::text IS NULL OR strpos(
                  lower(concat_ws(' ', tickets.code, tickets.subject, locations.name)),
                  lower($3)) > 0)
             AND ($4::text IS NULL OR statuses.status_group = $4)
             AND ($5::uuid IS NULL OR tickets.link_id = $5)
             AND ($6::uuid IS NULL OR tickets.location_id = $6)
           ORDER BY tickets.created_at DESC, tickets.id DESC
           LIMIT $7 OFFSET $8"#,
        user_id,
        id,
        filter.search,
        filter.group.map(|group| group.as_str()),
        filter.link_id,
        filter.location_id,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let tickets = rows
        .into_iter()
        .map(|row| {
            Ok(CustomerTicket {
                id: row.id,
                code: row.code,
                subject: row.subject,
                description: row.description,
                type_name: row.type_name,
                type_icon: parse_stored(&row.type_icon)?,
                status_name: row.status_name,
                status_colour: parse_stored(&row.status_colour)?,
                status_group: parse_stored(&row.status_group)?,
                project_name: row.project_name,
                location_id: row.location_id,
                location_name: row.location_name,
                link_id: row.link_id,
                link_code: row.link_code,
                details: row.details.0,
                is_answered: row.is_answered,
                merged_into_code: row.merged_into_code,
                merged_into_id: row.merged_into_id,
                can_reply_until: row
                    .resolved_at
                    .map(|moment| reopens_until(moment, row.reopen_days)),
                created_at: row.created_at,
                updated_at: row.updated_at,
                resolved_at: row.resolved_at,
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok((tickets, total))
}

/// Lists the messages of a ticket, oldest first. Check first whether the
/// customer sees the ticket.
pub async fn list_replies(
    conn: &mut PgConnection,
    ticket_id: Uuid,
) -> sqlx::Result<Vec<CustomerReply>> {
    sqlx::query_as!(
        CustomerReply,
        r#"SELECT entries.id, body, NOT is_from_customer AS "is_from_staff!",
                  CASE WHEN is_from_customer THEN coalesce(users.full_name, sender) END AS author_name,
                  entries.created_at, edited_at
           FROM ticket_entries AS entries
           LEFT JOIN users ON users.id = entries.author_id
           WHERE ticket_id = $1 AND is_public
           ORDER BY entries.created_at, entries.id"#,
        ticket_id
    )
    .fetch_all(conn)
    .await
}
