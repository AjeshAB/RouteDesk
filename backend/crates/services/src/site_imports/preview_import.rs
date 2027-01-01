//! Checking a file before it is imported.

use domain::{access::Actor, site_imports::ImportPreview};
use uuid::Uuid;

use super::shared::{load_plan, read_file, require_import};
use crate::{AppContext, ServiceResult};

/// Says what a file would add to a project and lists its mistakes. Saves
/// nothing.
pub async fn preview_import(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
    file: Vec<u8>,
) -> ServiceResult<ImportPreview> {
    require_import(actor)?;
    let sheet = read_file(file).await?;
    let mut conn = ctx.pool.acquire().await?;
    let plan = load_plan(&mut conn, actor, project_id, &sheet).await?;
    Ok(plan.preview)
}
