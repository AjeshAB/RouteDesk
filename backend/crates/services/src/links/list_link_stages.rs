//! Showing where a link stands and how it got there.

use domain::{
    access::{Actor, catalogue::links},
    links::{Stage, StageEvent, StageMove, moves_from},
};
use uuid::Uuid;

use super::shared::load_link;
use crate::{AppContext, ServiceResult};

/// The way of a link so far, and where it can go from here.
pub struct LinkStages {
    /// Stage now.
    pub stage: Stage,
    /// Steps that this person can take.
    pub moves: Vec<StageMove>,
    /// Steps taken, newest first.
    pub events: Vec<StageEvent>,
}

/// Loads the steps of a link. Customers see the stages and days, but neither
/// notes nor names.
pub async fn list_link_stages(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<LinkStages> {
    actor.require(links::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let link = load_link(&mut conn, actor, id).await?;
    let mut events = db::link_stages::list(&mut conn, id).await?;
    if actor.is_customer() {
        for event in &mut events {
            event.note = None;
            event.actor_name = None;
        }
    }
    Ok(LinkStages {
        stage: link.stage,
        moves: moves_from(link.stage)
            .filter(|step| actor.permissions.contains(step.permission))
            .copied()
            .collect(),
        events,
    })
}
