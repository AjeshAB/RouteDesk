//! Going back to the rule further up.

use domain::{
    access::{Actor, catalogue::alerts},
    alerts::{AlertEvent, AlertOwner},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};

use super::shared::load_target;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes the rule of a record, so that the one further up counts again. The
/// company's rules are the last ones and stay.
pub async fn reset_alert_rule(
    ctx: &AppContext,
    actor: &Actor,
    owner: AlertOwner,
    event: AlertEvent,
) -> ServiceResult<()> {
    actor.require(alerts::EDIT)?;
    if owner == AlertOwner::COMPANY {
        return Err(DomainError::Conflict(
            "The rules of the company cannot be removed. Switch the alert off instead.".to_owned(),
        )
        .into());
    }
    let mut tx = ctx.pool.begin().await?;
    load_target(&mut tx, actor, owner).await?;
    let rule = db::alert_rules::list(&mut tx)
        .await?
        .into_iter()
        .find(|rule| rule.event == event && rule.owner == owner)
        .ok_or(DomainError::NotFound("The alert rule"))?;
    db::alert_rules::delete(&mut tx, rule.id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::AlertRule, rule.id),
        ChangeAction::Deleted,
        Changes::between(Some(&rule.rule), None).labelled(event.info().label),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
