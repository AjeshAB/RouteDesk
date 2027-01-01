//! Changing a field that an administrator added.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    fields::{CustomField, CustomFieldInput},
};
use uuid::Uuid;

use super::shared::{explain_label_taken, load_custom_field};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Renames, moves, hides or requires a field. Stored values stay as they are.
pub async fn update_custom_field(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: CustomFieldInput,
) -> ServiceResult<CustomField> {
    actor.require(settings::EDIT_FIELDS)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_custom_field(&mut tx, id).await?;
    let input = input.checked(before.record, before.field_type)?;
    db::custom_fields::update(&mut tx, id, &input)
        .await
        .map_err(explain_label_taken)?;
    let after = CustomField {
        input,
        ..before.clone()
    };
    record_change(
        &mut tx,
        actor,
        (EntityType::Field, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
