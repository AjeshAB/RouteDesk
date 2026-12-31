//! Listing roles.

use domain::{
    access::{
        Actor,
        catalogue::{roles, users},
    },
    roles::Role,
};

use crate::{AppContext, ServiceResult};

/// Lists every role with its permissions and number of users.
///
/// Also open to people who can see users, who need it to choose roles.
pub async fn list_roles(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<Role>> {
    actor.require_any(&[roles::VIEW, users::VIEW])?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::roles::list(&mut conn).await?)
}
