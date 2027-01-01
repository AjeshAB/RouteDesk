//! Opening one role.

use domain::{
    access::{Actor, catalogue::roles},
    roles::Role,
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Loads one role.
pub async fn get_role(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Role> {
    actor.require(roles::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let role = db::roles::find(&mut conn, id).await?;
    Ok(role.ok_or(DomainError::NotFound("The role"))?)
}
