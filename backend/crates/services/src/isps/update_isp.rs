//! Changing an ISP.

use domain::{
    access::{Actor, catalogue::isps},
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    isps::{Isp, IspInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_isp};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
};

/// Stores changed details.
pub async fn update_isp(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: IspInput,
) -> ServiceResult<Isp> {
    actor.require(isps::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Isp).await?)?;
    let before = load_isp(&mut tx, id).await?;
    db::isps::update(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let after = load_isp(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Isp, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
