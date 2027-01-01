//! What customers can raise tickets for.

use domain::{
    access::{Actor, catalogue::tickets},
    fields::RecordKind,
    tickets::CustomerTicketType,
};

use super::shared::keys_not_asked;
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, require_customer},
};

/// Lists the types that customers can choose, in order.
pub async fn list_customer_ticket_types(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<CustomerTicketType>> {
    actor.require(tickets::CREATE)?;
    require_customer(actor)?;
    let mut conn = ctx.pool.acquire().await?;
    let fields = load_fields(&mut conn, RecordKind::Ticket).await?;
    let types = db::ticket_types::list(&mut conn).await?;
    Ok(types
        .into_iter()
        .filter(|item| item.input.is_active && item.input.is_for_customers)
        .map(|item| CustomerTicketType {
            id: item.id,
            hidden_fields: keys_not_asked(&fields, &item.input),
            name: item.input.name,
            description: item.input.description,
            icon: item.input.icon,
        })
        .collect())
}
