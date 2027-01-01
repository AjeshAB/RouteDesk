//! Downloading a list of tickets.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::TicketQuery,
};

use super::search_scope::{load_ticket_fields, load_viewer};
use crate::{AppContext, ServiceResult};

/// Most rows of one file, so that one request cannot fill the memory.
const MAX_ROWS: i64 = 5000;
/// Most columns of one file.
const MAX_COLUMNS: usize = 200;

/// Draws a spreadsheet of every ticket that matches, with the chosen columns
/// after the number and the subject.
pub async fn export_tickets(
    ctx: &AppContext,
    actor: &Actor,
    query: &TicketQuery,
    columns: &[String],
    utc_offset_minutes: i32,
) -> ServiceResult<Vec<u8>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let fields = load_ticket_fields(&mut conn).await?;
    let viewer = load_viewer(&mut conn, actor, utc_offset_minutes).await?;
    let filter = query.resolve(&fields, &viewer)?;
    let mut keys = vec!["code", "subject"];
    for key in columns {
        if !keys.contains(&key.as_str()) {
            keys.push(key);
        }
    }
    let chosen: Vec<_> = keys
        .iter()
        .filter_map(|key| fields.find(key).cloned())
        .collect();
    if chosen.len() != keys.len() || chosen.len() > MAX_COLUMNS {
        return Err(DomainError::field("columns", "Choose from the fields of tickets.").into());
    }
    let (ids, total) = db::ticket_search::list_ids(&mut conn, &filter, MAX_ROWS, 0).await?;
    if total > MAX_ROWS {
        return Err(DomainError::Conflict(format!(
            "These are {total} tickets. One file holds {MAX_ROWS}, so add a filter first."
        ))
        .into());
    }
    let tickets = db::tickets::find_many(&mut conn, &ids).await?;
    Ok(documents::ticket_export(
        &chosen,
        &tickets,
        utc_offset_minutes,
    )?)
}
