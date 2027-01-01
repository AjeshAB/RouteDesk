//! Adding a tax category.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    tax::{TaxCategory, TaxCategoryInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_tax_category};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a tax category. It has no rates yet, so nothing in it is taxed.
pub async fn create_tax_category(
    ctx: &AppContext,
    actor: &Actor,
    input: TaxCategoryInput,
) -> ServiceResult<TaxCategory> {
    actor.require(settings::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    if db::countries::find(&mut tx, &input.country_code)
        .await?
        .is_none()
    {
        return Err(DomainError::field("country_code", "Choose a country.").into());
    }
    let id = Uuid::now_v7();
    db::tax_categories::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let created = load_tax_category(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TaxCategory, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
