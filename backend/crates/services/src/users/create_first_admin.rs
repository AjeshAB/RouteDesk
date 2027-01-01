//! Creating an Admin from the command line.

use domain::users::UserInput;

use super::create_user::{CreatedUser, store_user};
use crate::{AppContext, ServiceResult};

/// Adds an Admin without anyone being signed in.
///
/// For setting up a new installation, or recovering one. Whoever can run it has
/// the database password anyway, so it checks no permission. Never expose it
/// through the API.
pub async fn create_first_admin(
    ctx: &AppContext,
    email: &str,
    full_name: &str,
) -> ServiceResult<CreatedUser> {
    let mut tx = ctx.pool.begin().await?;
    let admin_role_id = db::roles::lock_admin_role(&mut tx).await?;
    let input = UserInput::new(email, full_name, true, vec![admin_role_id], vec![])?;
    let roles = db::roles::find_many(&mut tx, &input.role_ids).await?;
    let created = store_user(&mut tx, None, &input, &roles).await?;
    tx.commit().await?;
    Ok(created)
}
