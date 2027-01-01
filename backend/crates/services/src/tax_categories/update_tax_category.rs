//! Changing a tax category.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    tax::{TaxCategory, TaxCategoryInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_tax_category};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Renames a tax category, switches it off, or changes its code. Issued invoices
/// stay as they are.
pub async fn update_tax_category(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: TaxCategoryInput,
) -> ServiceResult<TaxCategory> {
    actor.require(settings::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_tax_category(&mut tx, id).await?;
    db::tax_categories::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_tax_category(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TaxCategory, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
