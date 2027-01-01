//! Opening one team.

use domain::{
    access::{Actor, catalogue::teams},
    teams::Team,
};
use uuid::Uuid;

use super::shared::load_team;
use crate::{AppContext, ServiceResult};

/// Loads one team.
pub async fn get_team(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Team> {
    actor.require(teams::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_team(&mut conn, id).await
}
