//! The `alert_rules` table.

use domain::alerts::{AlertEvent, AlertOwner, AlertOwnerKind, AlertRule, AlertRuleInput};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::{alert_owner::owner_of, stored::parse_stored};

/// Lists every rule.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<AlertRule>> {
    sqlx::query!(
        r#"SELECT id, event, project_id, location_id, link_id,
                  settings AS "settings: Json<AlertRuleInput>"
           FROM alert_rules"#
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|row| {
        Ok(AlertRule {
            id: row.id,
            event: parse_stored(&row.event)?,
            owner: owner_of(row.project_id, row.location_id, row.link_id),
            rule: row.settings.0,
        })
    })
    .collect()
}

/// Stores a rule in place of the owner's earlier one, and returns its id.
pub async fn set(
    conn: &mut PgConnection,
    event: AlertEvent,
    owner: AlertOwner,
    rule: &AlertRuleInput,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO alert_rules (event, project_id, location_id, link_id, settings)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (event, project_id, location_id, link_id)
         DO UPDATE SET settings = EXCLUDED.settings
         RETURNING id",
        event.as_str(),
        owner.id_if(AlertOwnerKind::Project),
        owner.id_if(AlertOwnerKind::Location),
        owner.id_if(AlertOwnerKind::Link),
        Json(rule) as _
    )
    .fetch_one(conn)
    .await
}

/// Removes a rule.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM alert_rules WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
