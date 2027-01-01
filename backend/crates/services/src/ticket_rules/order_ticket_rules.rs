//! Choosing the order in which rules act.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    ticket_rules::TicketRule,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, shared::record_change};

/// Puts the rules in another order.
pub async fn order_ticket_rules(
    ctx: &AppContext,
    actor: &Actor,
    ids: Vec<Uuid>,
) -> ServiceResult<Vec<TicketRule>> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let before = db::ticket_rules::list(&mut tx).await?;
    let is_complete = ids.len() == before.len() && before.iter().all(|rule| ids.contains(&rule.id));
    if !is_complete {
        return Err(DomainError::Conflict(
            "Somebody else added or removed a rule in the meantime. Reload the page and try again."
                .to_owned(),
        )
        .into());
    }
    db::ticket_rules::set_order(&mut tx, &ids).await?;
    let after = db::ticket_rules::list(&mut tx).await?;
    let names = |rules: &[TicketRule]| -> Vec<String> {
        rules.iter().map(|rule| rule.input.name.clone()).collect()
    };
    let settings = db::ticket_settings::load(&mut tx).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, settings.id),
        ChangeAction::Updated,
        Changes::default().compare("order_of_rules", &names(&before), &names(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
