//! Listing teams.

use domain::{
    access::{
        Actor,
        catalogue::{teams, tickets, users},
    },
    teams::Team,
};

use crate::{AppContext, ServiceResult};

/// Lists every team, those in use first.
///
/// Also open to staff who can see users or tickets, who need it to choose a team.
pub async fn list_teams(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<Team>> {
    actor.require_staff()?;
    actor.require_any(&[teams::VIEW, users::VIEW, tickets::VIEW, tickets::CREATE])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::teams::list(&mut conn).await?)
}
