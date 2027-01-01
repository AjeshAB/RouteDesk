//! Listing the rules that count for a record.

use domain::{
    access::{Actor, catalogue::alerts},
    alerts::{AlertEvent, AlertOwner, EffectiveAlertRule, closest_rule},
};

use super::shared::load_target;
use crate::{AppContext, ServiceResult};

/// Lists the rule for every event, with the place where it was set.
pub async fn list_alert_rules(
    ctx: &AppContext,
    actor: &Actor,
    owner: AlertOwner,
) -> ServiceResult<Vec<EffectiveAlertRule>> {
    actor.require(alerts::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let target = load_target(&mut conn, actor, owner).await?;
    let rules = db::alert_rules::list(&mut conn).await?;
    let effective = AlertEvent::ALL.into_iter().filter_map(|event| {
        let rule = closest_rule(&rules, event, target)?;
        Some(EffectiveAlertRule {
            event: event.info(),
            source: rule.owner,
            rule: rule.rule.clone(),
        })
    });
    Ok(effective.collect())
}
