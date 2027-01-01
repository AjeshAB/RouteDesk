//! Adding an ISP.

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

/// Adds an ISP.
pub async fn create_isp(ctx: &AppContext, actor: &Actor, input: IspInput) -> ServiceResult<Isp> {
    actor.require(isps::CREATE)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    let input = input.checked(&load_fields(&mut tx, RecordKind::Isp).await?)?;
    db::isps::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let created = load_isp(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Isp, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
