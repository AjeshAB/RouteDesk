//! Changing how a link is monitored.

use domain::{
    access::{Actor, catalogue::monitoring},
    change_log::{ChangeAction, Changes, EntityType},
    monitoring::{MonitorInput, MonitoringDetails},
};
use uuid::Uuid;

use super::{save_check::stop_monitoring, shared::describe};
use crate::{AppContext, ServiceResult, links::load_link, shared::record_change};

/// Switches the monitoring of a link on or off, or changes the address that is
/// pinged. What was found so far stays.
pub async fn set_link_monitor(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
    input: MonitorInput,
) -> ServiceResult<MonitoringDetails> {
    actor.require(monitoring::TOGGLE)?;
    let (input, _) = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    let link = load_link(&mut tx, actor, link_id).await?;
    let before = db::link_monitors::find(&mut tx, link_id).await?.settings;
    db::link_monitors::set_settings(&mut tx, link_id, &input).await?;
    if !input.is_on {
        stop_monitoring(&mut tx, link_id).await?;
    }
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, link_id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&input)).labelled("Monitoring"),
    )
    .await?;
    let after = describe(&mut tx, &link).await?;
    tx.commit().await?;
    Ok(after)
}
