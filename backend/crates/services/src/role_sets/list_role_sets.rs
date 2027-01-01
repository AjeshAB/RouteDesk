//! Listing role sets.

use domain::{
    access::{
        Actor,
        catalogue::{roles, users},
    },
    roles::RoleSet,
};

use crate::{AppContext, ServiceResult};

/// Lists every role set with its roles.
///
/// Also open to people who can see users, who need it to apply a set.
pub async fn list_role_sets(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<RoleSet>> {
    actor.require_any(&[roles::VIEW, users::VIEW])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::role_sets::list(&mut conn).await?)
}
