//! The empty spreadsheet for an import.

use domain::{access::Actor, site_imports::ImportColumns};
use uuid::Uuid;

use super::shared::{load_reference, require_import};
use crate::{AppContext, ServiceResult};

/// Draws the template for a project. It has the fields and the choices that
/// RouteDesk has at this moment.
pub async fn get_import_template(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
) -> ServiceResult<Vec<u8>> {
    require_import(actor)?;
    let mut conn = ctx.pool.acquire().await?;
    let reference = load_reference(&mut conn, actor, project_id).await?;
    Ok(documents::site_import_template(&ImportColumns::new(
        &reference,
    ))?)
}
