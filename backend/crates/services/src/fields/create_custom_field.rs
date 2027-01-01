//! Adding a field.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    fields::{CustomField, NewCustomField},
};
use uuid::Uuid;

use super::shared::explain_label_taken;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a field to a kind of record. Its form, page, checks and history follow.
pub async fn create_custom_field(
    ctx: &AppContext,
    actor: &Actor,
    new: NewCustomField,
) -> ServiceResult<CustomField> {
    actor.require(settings::EDIT_FIELDS)?;
    let created = CustomField {
        id: Uuid::now_v7(),
        record: new.record,
        field_type: new.field_type,
        input: new.field.checked(new.record, new.field_type)?,
    };
    let mut tx = ctx.pool.begin().await?;
    db::custom_fields::insert(&mut tx, &created)
        .await
        .map_err(explain_label_taken)?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Field, created.id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
