//! Adding a billing profile.

use domain::{
    access::{Actor, catalogue::projects},
    change_log::{ChangeAction, Changes, EntityType},
    projects::{BillingProfile, BillingProfileInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_seller_gone, load_billing_profile, settle_default};
use crate::{AppContext, ServiceResult, projects::load_project, shared::record_change};

/// Adds a billing profile to a project.
pub async fn create_billing_profile(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
    input: BillingProfileInput,
) -> ServiceResult<BillingProfile> {
    actor.require(projects::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    load_project(&mut tx, actor, project_id).await?;
    let mut input = check_input(&mut tx, input).await?;
    let id = Uuid::now_v7();
    settle_default(&mut tx, project_id, id, &mut input).await?;
    db::billing_profiles::insert(&mut tx, id, project_id, &input)
        .await
        .map_err(explain_seller_gone)?;
    let created = load_billing_profile(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, project_id),
        ChangeAction::Updated,
        Changes::between(None, Some(&created))
            .labelled(&format!("Billing profile {}", created.legal_name)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
