//! Adding a rule.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    ticket_rules::{TicketRule, TicketRuleInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_taken, load_ticket_rule};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a rule.
pub async fn create_ticket_rule(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketRuleInput,
) -> ServiceResult<TicketRule> {
    actor.require(tickets::CONFIGURE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, input).await?;
    db::ticket_rules::insert(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let created = load_ticket_rule(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
