//! Setting a rule.

use domain::{
    access::{Actor, catalogue::alerts},
    alerts::{AlertEvent, AlertOwner, AlertRuleInput},
    change_log::{ChangeAction, Changes, EntityType},
};

use super::shared::load_target;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Sets the rule of a record for an event, in place of the one further up.
pub async fn set_alert_rule(
    ctx: &AppContext,
    actor: &Actor,
    owner: AlertOwner,
    event: AlertEvent,
    input: AlertRuleInput,
) -> ServiceResult<()> {
    actor.require(alerts::EDIT)?;
    let input = input.checked(event)?;
    let mut tx = ctx.pool.begin().await?;
    load_target(&mut tx, actor, owner).await?;
    let before = db::alert_rules::list(&mut tx)
        .await?
        .into_iter()
        .find(|rule| rule.event == event && rule.owner == owner);
    let id = db::alert_rules::set(&mut tx, event, owner, &input).await?;
    let action = if before.is_some() {
        ChangeAction::Updated
    } else {
        ChangeAction::Created
    };
    let changes = Changes::between(before.map(|rule| rule.rule).as_ref(), Some(&input));
    record_change(
        &mut tx,
        actor,
        (EntityType::AlertRule, id),
        action,
        changes.labelled(event.info().label),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
