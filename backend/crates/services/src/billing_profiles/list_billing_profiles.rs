//! Listing the billing profiles of a project.

use domain::{
    access::{Actor, catalogue::projects},
    fields::RecordKind,
    projects::BillingProfile,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, projects::load_project};

/// Lists the billing profiles of a project. Customers get them without internal
/// details.
pub async fn list_billing_profiles(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
) -> ServiceResult<Vec<BillingProfile>> {
    actor.require(projects::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_project(&mut conn, actor, project_id).await?;
    let mut profiles = db::billing_profiles::list(&mut conn, project_id).await?;
    if actor.is_customer() {
        for profile in &mut profiles {
            profile.details.hide_internal(RecordKind::BillingProfile);
        }
    }
    Ok(profiles)
}
