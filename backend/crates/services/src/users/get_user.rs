//! Opening one user.

use domain::{
    access::{Actor, catalogue::users},
    shared::DomainError,
    users::User,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Loads one user with their roles.
pub async fn get_user(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<User> {
    actor.require(users::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let user = db::users::find(&mut conn, id).await?;
    Ok(user.ok_or(DomainError::NotFound("The user"))?)
}
