//! The `tickets` table.

use chrono::{DateTime, Utc};
use domain::{
    fields::Details,
    tickets::{Ticket, TicketInput, TicketPerson, TicketTimes},
};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `tickets` row with the names of what it refers to.
struct TicketRow {
    id: Uuid,
    code: String,
    subject: String,
    description: Option<String>,
    type_id: Uuid,
    type_name: String,
    type_icon: String,
    status_id: Uuid,
    status_name: String,
    status_colour: String,
    status_group: String,
    priority_id: Uuid,
    priority_name: String,
    priority_colour: String,
    team_id: Option<Uuid>,
    team_name: Option<String>,
    project_id: Option<Uuid>,
    project_name: Option<String>,
    location_id: Option<Uuid>,
    location_name: Option<String>,
    link_id: Option<Uuid>,
    link_code: Option<String>,
    link_circuit: Option<String>,
    isp_name: Option<String>,
    other_link_works: Option<bool>,
    link_stage: Option<String>,
    follows_link: bool,
    is_for_customer: bool,
    awaits_reply: bool,
    email_addresses: Vec<String>,
    emails_replies: bool,
    assignees: Json<Vec<TicketPerson>>,
    followers: Json<Vec<TicketPerson>>,
    details: Json<Details>,
    created_by_name: Option<String>,
    sender: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    resolved_at: Option<DateTime<Utc>>,
    tags: Vec<String>,
    merged_into_id: Option<Uuid>,
    merged_into_code: Option<String>,
    time_state: Option<String>,
    next_due_at: Option<DateTime<Utc>>,
    first_reply_due_at: Option<DateTime<Utc>>,
    first_replied_at: Option<DateTime<Utc>>,
    resolution_due_at: Option<DateTime<Utc>>,
}

impl TryFrom<TicketRow> for Ticket {
    type Error = sqlx::Error;

    fn try_from(row: TicketRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            subject: row.subject,
            description: row.description,
            type_id: row.type_id,
            type_name: row.type_name,
            type_icon: parse_stored(&row.type_icon)?,
            status_id: row.status_id,
            status_name: row.status_name,
            status_colour: parse_stored(&row.status_colour)?,
            status_group: parse_stored(&row.status_group)?,
            priority_id: row.priority_id,
            priority_name: row.priority_name,
            priority_colour: parse_stored(&row.priority_colour)?,
            team_id: row.team_id,
            team_name: row.team_name,
            project_id: row.project_id,
            project_name: row.project_name,
            location_id: row.location_id,
            location_name: row.location_name,
            link_id: row.link_id,
            link_code: row.link_code,
            link_circuit: row.link_circuit,
            isp_name: row.isp_name,
            other_link_works: row.other_link_works,
            link_stage: row.link_stage.as_deref().map(parse_stored).transpose()?,
            follows_link: row.follows_link,
            is_for_customer: row.is_for_customer,
            awaits_reply: row.awaits_reply,
            email_addresses: row.email_addresses,
            emails_replies: row.emails_replies,
            assignees: row.assignees.0,
            followers: row.followers.0,
            details: row.details.0,
            created_by_name: row.created_by_name,
            sender: row.sender,
            created_at: row.created_at,
            updated_at: row.updated_at,
            resolved_at: row.resolved_at,
            tags: row.tags,
            merged_into_id: row.merged_into_id,
            merged_into_code: row.merged_into_code,
            times: TicketTimes {
                state: row.time_state.as_deref().map(parse_stored).transpose()?,
                next_due_at: row.next_due_at,
                first_reply_due_at: row.first_reply_due_at,
                first_replied_at: row.first_replied_at,
                resolution_due_at: row.resolution_due_at,
            },
        })
    }
}

/// Loads one ticket.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Ticket>> {
    Ok(find_many(conn, &[id]).await?.pop())
}

/// Loads tickets in the order of their ids. Those that are gone are left out.
pub async fn find_many(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<Vec<Ticket>> {
    let rows = sqlx::query_as!(
        TicketRow,
        r#"SELECT tickets.id, tickets.code, tickets.subject, tickets.description,
                  tickets.type_id, types.name AS type_name, types.icon AS type_icon,
                  tickets.status_id, statuses.name AS status_name,
                  statuses.colour AS status_colour, statuses.status_group,
                  tickets.priority_id, priorities.name AS priority_name,
                  priorities.colour AS priority_colour,
                  tickets.team_id, teams.name AS "team_name?",
                  tickets.project_id, projects.name AS "project_name?",
                  tickets.location_id, locations.name AS "location_name?",
                  tickets.link_id, links.code AS "link_code?",
                  links.circuit_id AS "link_circuit?", isps.name AS "isp_name?",
                  CASE WHEN tickets.location_id IS NOT NULL THEN EXISTS (
                      SELECT 1 FROM links AS others
                      LEFT JOIN link_monitors ON link_monitors.link_id = others.id
                      WHERE others.location_id = tickets.location_id
                        AND others.id IS DISTINCT FROM tickets.link_id
                        AND others.stage = 'live'
                        AND link_monitors.status IS DISTINCT FROM 'down') END AS other_link_works,
                  links.stage AS "link_stage?", tickets.follows_link,
                  tickets.is_for_customer, tickets.awaits_reply, tickets.email_addresses,
                  tickets.email_addresses <> '{}' AND EXISTS (
                      SELECT 1 FROM ticket_email_messages WHERE event = 'replied' AND is_on)
                      AS "emails_replies!",
                  (SELECT coalesce(json_agg(
                              json_build_object('id', users.id, 'full_name', users.full_name)
                              ORDER BY lower(users.full_name), users.id), '[]')
                   FROM ticket_assignees
                   JOIN users ON users.id = ticket_assignees.user_id
                   WHERE ticket_assignees.ticket_id = tickets.id)
                      AS "assignees!: Json<Vec<TicketPerson>>",
                  (SELECT coalesce(json_agg(
                              json_build_object('id', users.id, 'full_name', users.full_name)
                              ORDER BY lower(users.full_name), users.id), '[]')
                   FROM ticket_watchers
                   JOIN users ON users.id = ticket_watchers.user_id
                   WHERE ticket_watchers.ticket_id = tickets.id)
                      AS "followers!: Json<Vec<TicketPerson>>",
                  tickets.details AS "details: Json<Details>",
                  creators.full_name AS "created_by_name?", tickets.sender,
                  tickets.created_at, tickets.updated_at, tickets.resolved_at,
                  tickets.tags, tickets.merged_into_id,
                  targets.code AS "merged_into_code?", tickets.time_state,
                  tickets.next_due_at, tickets.first_reply_due_at, tickets.first_replied_at,
                  tickets.resolution_due_at
           FROM tickets
           JOIN ticket_types AS types ON types.id = tickets.type_id
           JOIN ticket_statuses AS statuses ON statuses.id = tickets.status_id
           JOIN ticket_priorities AS priorities ON priorities.id = tickets.priority_id
           LEFT JOIN teams ON teams.id = tickets.team_id
           LEFT JOIN projects ON projects.id = tickets.project_id
           LEFT JOIN locations ON locations.id = tickets.location_id
           LEFT JOIN links ON links.id = tickets.link_id
           LEFT JOIN isps ON isps.id = links.isp_id
           LEFT JOIN users AS creators ON creators.id = tickets.created_by
           LEFT JOIN tickets AS targets ON targets.id = tickets.merged_into_id
           WHERE tickets.id = ANY ($1)
           ORDER BY array_position($1, tickets.id)"#,
        ids
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(Ticket::try_from).collect()
}

/// Makes others who change this ticket wait until this transaction ends.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("SELECT id FROM tickets WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(conn)
        .await?;
    Ok(())
}

/// Counts the tickets of a team that are not done.
pub async fn count_unresolved_of_team(conn: &mut PgConnection, team_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM tickets
           WHERE team_id = $1 AND resolved_at IS NULL"#,
        team_id
    )
    .fetch_one(conn)
    .await
}

/// Whether any ticket has this status.
pub async fn has_status(conn: &mut PgConnection, status_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM tickets WHERE status_id = $1) AS "exists!""#,
        status_id
    )
    .fetch_one(conn)
    .await
}

/// Lists the tickets that follow a link, newest first. Those that were merged
/// into another one are over for good.
pub async fn list_following(conn: &mut PgConnection, link_id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM tickets
         WHERE link_id = $1 AND follows_link AND merged_into_id IS NULL
         ORDER BY created_at DESC, id DESC",
        link_id
    )
    .fetch_all(conn)
    .await
}

/// A ticket to store, besides what a person enters.
pub struct NewTicket {
    /// Its id.
    pub id: Uuid,
    /// Its first status.
    pub status_id: Uuid,
    /// Who raises it. Empty for RouteDesk itself.
    pub created_by: Option<Uuid>,
    /// Whether its link decides how it goes on.
    pub follows_link: bool,
    /// Whether a customer raised it and waits for an answer.
    pub awaits_reply: bool,
    /// Who gets the emails about it.
    pub email_addresses: Vec<String>,
    /// Name and address of whoever raised it by email.
    pub sender: Option<String>,
}

/// Stores a new ticket, whose code continues the numbering.
pub async fn insert(
    conn: &mut PgConnection,
    new: NewTicket,
    input: &TicketInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO tickets
             (id, code, subject, description, type_id, status_id, priority_id, team_id,
              project_id, location_id, link_id, details, created_by, is_for_customer,
              follows_link, awaits_reply, email_addresses, sender)
         SELECT $1, code_prefix || '-' || nextval('ticket_numbers'),
                $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15,
                $16, $17
         FROM ticket_settings",
        new.id,
        input.subject,
        input.description,
        input.type_id,
        new.status_id,
        input.priority_id,
        input.team_id,
        input.project_id,
        input.location_id,
        input.link_id,
        Json(&input.details) as _,
        new.created_by,
        input.is_for_customer,
        new.follows_link,
        new.awaits_reply,
        &new.email_addresses,
        new.sender
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed ticket. One that is about another link now no longer follows
/// the old one.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &TicketInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets
         SET subject = $2, description = $3, type_id = $4, priority_id = $5, team_id = $6,
             project_id = $7, location_id = $8, link_id = $9, details = $10, updated_at = now(),
             is_for_customer = $11,
             follows_link = follows_link AND link_id IS NOT DISTINCT FROM $9
         WHERE id = $1",
        id,
        input.subject,
        input.description,
        input.type_id,
        input.priority_id,
        input.team_id,
        input.project_id,
        input.location_id,
        input.link_id,
        Json(&input.details) as _,
        input.is_for_customer
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a new status together with the details that came with it. A ticket
/// that stays resolved keeps the time at which it was done, and the ticket that
/// it was merged into.
pub async fn set_status(
    conn: &mut PgConnection,
    id: Uuid,
    status_id: Uuid,
    details: &Details,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets
         SET status_id = $2, details = $3, updated_at = now(),
             resolved_at = CASE ticket_statuses.status_group
                 WHEN 'resolved' THEN coalesce(tickets.resolved_at, now())
             END,
             merged_into_id = CASE ticket_statuses.status_group
                 WHEN 'resolved' THEN tickets.merged_into_id
             END,
             awaits_reply = tickets.awaits_reply AND ticket_statuses.status_group <> 'resolved'
         FROM ticket_statuses
         WHERE tickets.id = $1 AND ticket_statuses.id = $2",
        id,
        status_id,
        Json(details) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Replaces the tags of a ticket.
pub async fn set_tags(conn: &mut PgConnection, id: Uuid, tags: &[String]) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET tags = $2, updated_at = now() WHERE id = $1",
        id,
        tags
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Lists every tag that a ticket has, by name.
pub async fn list_tags(conn: &mut PgConnection) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"SELECT tag AS "tag!"
           FROM (SELECT DISTINCT unnest(tags) AS tag FROM tickets) AS used
           ORDER BY lower(tag), tag"#
    )
    .fetch_all(conn)
    .await
}

/// Notes that one ticket goes on as another, with everything that was merged
/// into the first one before. Its notes and files move along, and its followers
/// follow the other one as well.
pub async fn merge(conn: &mut PgConnection, id: Uuid, into_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET merged_into_id = $2 WHERE id = $1 OR merged_into_id = $1",
        id,
        into_id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE ticket_entries SET ticket_id = $2 WHERE ticket_id = $1",
        id,
        into_id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO ticket_watchers (ticket_id, user_id)
         SELECT $2, user_id FROM ticket_watchers WHERE ticket_id = $1
         ON CONFLICT DO NOTHING",
        id,
        into_id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE files SET ticket_id = $2 WHERE ticket_id = $1",
        id,
        into_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Replaces the addresses that emails about a ticket go to.
pub async fn set_email_addresses(
    conn: &mut PgConnection,
    id: Uuid,
    addresses: &[String],
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET email_addresses = $2, updated_at = now() WHERE id = $1",
        id,
        addresses
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Finds the ticket with one of these codes.
pub async fn find_by_code(conn: &mut PgConnection, codes: &[String]) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM tickets WHERE code = ANY ($1) ORDER BY created_at DESC LIMIT 1",
        codes
    )
    .fetch_optional(conn)
    .await
}

/// Passes a ticket to another team.
pub async fn set_team(conn: &mut PgConnection, id: Uuid, team_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET team_id = $2, updated_at = now() WHERE id = $1",
        id,
        team_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes whether the customer waits for an answer.
pub async fn set_awaits_reply(
    conn: &mut PgConnection,
    id: Uuid,
    awaits_reply: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET awaits_reply = $2, updated_at = now() WHERE id = $1",
        id,
        awaits_reply
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Keeps the replies and files of a ticket for staff and emails nobody any more, because the ticket will be
/// seen by a customer whom they were not meant for.
pub async fn hide_from_customers(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tickets SET email_addresses = '{}' WHERE id = $1",
        id
    )
    .execute(&mut *conn)
    .await?;
    crate::ticket_emails::drop_waiting(conn, id, &[]).await?;
    sqlx::query!(
        "UPDATE ticket_entries SET is_public = FALSE WHERE ticket_id = $1 AND is_public",
        id
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE files SET audience = 'staff' WHERE ticket_id = $1 AND audience = 'customer'",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that something happened to a ticket outside its own row.
pub async fn touch(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE tickets SET updated_at = now() WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Notes that a person did something to a ticket, as opposed to a rule.
pub async fn note_activity(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE tickets SET active_at = now() WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Removes a ticket with its timeline and files.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM tickets WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
