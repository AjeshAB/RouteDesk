//! Showing, hiding or requiring a built-in field.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    fields::{FieldRule, RecordKind},
    shared::DomainError,
};

use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Sets the rule of a built-in field. A custom field keeps its rule with the
/// rest of its details.
pub async fn set_field_rule(
    ctx: &AppContext,
    actor: &Actor,
    record: RecordKind,
    key: &str,
    rule: FieldRule,
) -> ServiceResult<FieldRule> {
    actor.require(settings::EDIT_FIELDS)?;
    let rule = rule.checked(record)?;
    let mut tx = ctx.pool.begin().await?;
    let fields = load_fields(&mut tx, record).await?;
    let field = fields
        .find(key)
        .filter(|field| field.custom_id.is_none())
        .ok_or(DomainError::NotFound("The field"))?;
    let id = db::field_settings::set(&mut tx, record, key, rule).await?;
    let changes = Changes::default()
        .compare("is_shown", &field.rule.is_shown, &rule.is_shown)
        .compare(
            "required_from",
            &field.rule.required_from,
            &rule.required_from,
        )
        .labelled(&field.label);
    record_change(
        &mut tx,
        actor,
        (EntityType::Field, id),
        ChangeAction::Updated,
        changes,
    )
    .await?;
    tx.commit().await?;
    Ok(rule)
}
