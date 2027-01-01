//! The `ticket_rules` table, and `ticket_rule_runs`, which remembers what rules
//! that go by the time have done.

use domain::ticket_rules::{RuleAction, RuleField, TicketRule, TicketRuleInput};
use domain::tickets::TicketCondition;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// What the column `settings` holds.
#[derive(Debug, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    changed_fields: Vec<RuleField>,
    #[serde(default)]
    after_hours: Option<u32>,
    conditions: Vec<TicketCondition>,
    actions: Vec<RuleAction>,
}

impl From<&TicketRuleInput> for Settings {
    fn from(input: &TicketRuleInput) -> Self {
        Self {
            changed_fields: input.changed_fields.clone(),
            after_hours: input.after_hours,
            conditions: input.conditions.clone(),
            actions: input.actions.clone(),
        }
    }
}

/// Lists every rule, in the order in which they act.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<TicketRule>> {
    let rows = sqlx::query!(
        r#"SELECT id, name, is_active, trigger, settings AS "settings: Json<Settings>"
           FROM ticket_rules ORDER BY position, lower(name)"#
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            let settings = row.settings.0;
            Ok(TicketRule {
                id: row.id,
                input: TicketRuleInput {
                    name: row.name,
                    is_active: row.is_active,
                    trigger: parse_stored(&row.trigger)?,
                    changed_fields: settings.changed_fields,
                    after_hours: settings.after_hours,
                    conditions: settings.conditions,
                    actions: settings.actions,
                },
            })
        })
        .collect()
}

/// Stores a new rule, which acts after all others.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketRuleInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_rules (id, name, is_active, trigger, settings, position)
         SELECT $1, $2, $3, $4, $5, coalesce(max(position), 0) + 1 FROM ticket_rules",
        id,
        input.name,
        input.is_active,
        input.trigger.as_str(),
        Json(Settings::from(input)) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed rule.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &TicketRuleInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_rules SET name = $2, is_active = $3, trigger = $4, settings = $5
         WHERE id = $1",
        id,
        input.name,
        input.is_active,
        input.trigger.as_str(),
        Json(Settings::from(input)) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Puts the rules in the order of these ids.
pub async fn set_order(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_rules SET position = array_position($1, id) WHERE id = ANY ($1)",
        ids
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a rule.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM ticket_rules WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Names the rules that send this saved reply.
pub async fn names_by_saved_reply(
    conn: &mut PgConnection,
    saved_reply_id: Uuid,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        "SELECT name FROM ticket_rules
         WHERE settings -> 'actions' @>
               jsonb_build_array(jsonb_build_object('saved_reply_id', $1::uuid))
         ORDER BY position",
        saved_reply_id
    )
    .fetch_all(conn)
    .await
}

/// A ticket for which the time has come, and what happened.
pub struct TimedTicket {
    /// The ticket.
    pub ticket_id: Uuid,
    /// Names what happened, so that the rule acts on it once.
    pub reason: String,
}

/// Lists tickets with which a rule that goes by the time has something new to do.
/// Whether they meet its conditions is not looked at yet.
pub async fn list_timed(
    conn: &mut PgConnection,
    rule: &TicketRule,
    limit: i64,
) -> sqlx::Result<Vec<TimedTicket>> {
    let hours = rule.input.after_hours.map(i64::from);
    sqlx::query_as!(
        TimedTicket,
        r#"SELECT ticket_id AS "ticket_id!", reason AS "reason!"
           FROM (
               SELECT id AS ticket_id, 'silent:' || extract(epoch FROM active_at) AS reason
               FROM tickets
               WHERE $2 = 'silent' AND resolved_at IS NULL
                 AND active_at <= now() - make_interval(hours => $3::bigint::integer)
               UNION ALL
               SELECT tickets.id, $2 || ':' || ends.name
               FROM tickets, LATERAL (VALUES
                   ('first_reply', first_reply_warn_at, first_reply_due_at,
                    first_replied_at IS NULL),
                   ('resolution', resolution_warn_at, resolution_due_at, TRUE)
               ) AS ends (name, warn_at, due_at, is_waiting)
               WHERE clock_started_at IS NOT NULL AND is_waiting
                 AND CASE $2
                     WHEN 'due_soon' THEN warn_at <= now() AND due_at > now()
                     WHEN 'late' THEN due_at <= now()
                     ELSE FALSE
                 END
           ) AS found
           WHERE NOT EXISTS (
               SELECT 1 FROM ticket_rule_runs AS runs
               WHERE runs.rule_id = $1 AND runs.ticket_id = found.ticket_id
                 AND runs.reason = found.reason)
           ORDER BY ticket_id LIMIT $4"#,
        rule.id,
        rule.input.trigger.as_str(),
        hours,
        limit
    )
    .fetch_all(conn)
    .await
}

/// Remembers that a rule looked at what happened.
pub async fn note_run(
    conn: &mut PgConnection,
    rule: &TicketRule,
    timed: &TimedTicket,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO ticket_rule_runs (rule_id, ticket_id, reason) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING",
        rule.id,
        timed.ticket_id,
        timed.reason
    )
    .execute(conn)
    .await?;
    Ok(())
}
