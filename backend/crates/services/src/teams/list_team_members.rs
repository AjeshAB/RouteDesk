//! Listing the people in a team.

use domain::{
    access::{Actor, catalogue::teams},
    teams::TeamMember,
};
use uuid::Uuid;

use super::shared::load_team;
use crate::{AppContext, ServiceResult};

/// Lists the people in a team, leads first.
pub async fn list_team_members(
    ctx: &AppContext,
    actor: &Actor,
    team_id: Uuid,
) -> ServiceResult<Vec<TeamMember>> {
    actor.require(teams::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_team(&mut conn, team_id).await?;
    Ok(db::teams::list_members(&mut conn, team_id).await?)
}
