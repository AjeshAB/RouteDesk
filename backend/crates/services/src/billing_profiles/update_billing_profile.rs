//! Changing a billing profile.

use domain::{
    access::{Actor, catalogue::projects},
    change_log::{ChangeAction, Changes, EntityType},
    projects::{BillingProfile, BillingProfileInput},
};
use uuid::Uuid;

use super::shared::{check_input, explain_seller_gone, load_billing_profile, settle_default};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed billing profile.
pub async fn update_billing_profile(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: BillingProfileInput,
) -> ServiceResult<BillingProfile> {
    actor.require(projects::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_billing_profile(&mut tx, actor, id).await?;
    let mut input = check_input(&mut tx, input).await?;
    settle_default(&mut tx, before.project_id, id, &mut input).await?;
    db::billing_profiles::update(&mut tx, id, &input)
        .await
        .map_err(explain_seller_gone)?;
    let after = load_billing_profile(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, before.project_id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after))
            .labelled(&format!("Billing profile {}", before.legal_name)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
