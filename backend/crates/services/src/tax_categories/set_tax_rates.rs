//! Changing tax rates.

use std::collections::BTreeMap;

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    tax::{RateSetInput, TaxCategory},
};
use uuid::Uuid;

use super::shared::load_tax_category;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores the rates that apply from a day on. Older rates stay, and so do issued
/// invoices.
pub async fn set_tax_rates(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: RateSetInput,
) -> ServiceResult<TaxCategory> {
    actor.require(settings::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_tax_category(&mut tx, id).await?;
    db::tax_categories::replace_rates(&mut tx, id, &input).await?;
    let after = load_tax_category(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::TaxCategory, id),
        ChangeAction::Updated,
        Changes::between(Some(&readable(&before)), Some(&readable(&after))),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

/// Rates as one line per day, for the history: "From 2017-07-01" with "CGST 9%,
/// SGST 9% (same_region)".
fn readable(category: &TaxCategory) -> BTreeMap<String, Vec<String>> {
    let mut sets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rate in &category.rates {
        sets.entry(format!("Rates from {}", rate.valid_from))
            .or_default()
            .push(format!(
                "{} {}% ({})",
                rate.name,
                f64::from(rate.rate_bp) / 100.0,
                rate.situation.as_str().replace('_', " ")
            ));
    }
    sets
}
