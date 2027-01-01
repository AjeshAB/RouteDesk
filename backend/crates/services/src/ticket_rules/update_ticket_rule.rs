//! Changing a rule.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    ticket_rules::{TicketRule, TicketRuleInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_taken, load_ticket_rule};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes a rule.
pub async fn update_ticket_rule(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TicketRuleInput,
) -> ServiceResult<TicketRule> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_ticket_rule(&mut tx, id).await?;
    let input = check_input(&mut tx, input).await?;
    db::ticket_rules::update(&mut tx, id, &input)
        .await
        .map_err(explain_taken)?;
    let after = load_ticket_rule(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
