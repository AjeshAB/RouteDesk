//! Listing teams.

use domain::{
    access::{
        Actor,
        catalogue::{teams, users},
    },
    teams::Team,
};

use crate::{AppContext, ServiceResult};

/// Lists every team, those in use first.
///
/// Also open to people who can see users, who need it to put someone in a team.
pub async fn list_teams(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<Team>> {
    actor.require_any(&[teams::VIEW, users::VIEW])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::teams::list(&mut conn).await?)
}
