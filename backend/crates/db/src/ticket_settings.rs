//! The `ticket_settings` table, which has a single row, and `ticket_stage_teams`.

use chrono::NaiveDate;
use domain::tickets::{StageTeam, TicketSettings, TicketSettingsInput};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Loads the settings.
pub async fn load(conn: &mut PgConnection) -> sqlx::Result<TicketSettings> {
    let row = sqlx::query!(
        "SELECT id, code_prefix, new_status_id, reopen_status_id, reopen_days, connection_type_id,
                link_down_type_id, link_down_minutes, payment_type_id, payment_days, warn_percent
         FROM ticket_settings"
    )
    .fetch_one(&mut *conn)
    .await?;
    let stage_teams = sqlx::query!("SELECT stage, team_id FROM ticket_stage_teams ORDER BY stage")
        .fetch_all(conn)
        .await?
        .into_iter()
        .map(|row| {
            Ok(StageTeam {
                stage: parse_stored(&row.stage)?,
                team_id: row.team_id,
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok(TicketSettings {
        id: row.id,
        input: TicketSettingsInput {
            code_prefix: row.code_prefix,
            new_status_id: row.new_status_id,
            reopen_status_id: row.reopen_status_id,
            reopen_days: row.reopen_days,
            connection_type_id: row.connection_type_id,
            link_down_type_id: row.link_down_type_id,
            link_down_minutes: row.link_down_minutes,
            payment_type_id: row.payment_type_id,
            payment_days: row.payment_days,
            warn_percent: row.warn_percent,
            stage_teams,
        },
    })
}

/// The day from which on payments that fall due get a ticket.
pub async fn payment_tickets_since(conn: &mut PgConnection) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!("SELECT payment_since FROM ticket_settings")
        .fetch_one(conn)
        .await
}

/// Makes others who change the settings or lists of tickets wait until this
/// transaction ends. The lists depend on each other, so two changes that are
/// fine on their own could break a rule together.
pub async fn lock(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("SELECT id FROM ticket_settings FOR UPDATE")
        .fetch_one(conn)
        .await?;
    Ok(())
}

/// Stores changed settings.
pub async fn update(conn: &mut PgConnection, input: &TicketSettingsInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_settings
         SET code_prefix = $1, new_status_id = $2, reopen_status_id = $3, reopen_days = $4,
             connection_type_id = $5, link_down_type_id = $6, link_down_minutes = $7,
             warn_percent = $8, payment_days = $10, payment_type_id = $9,
             -- Switched on, it starts with what falls due from now on.
             payment_since = CASE WHEN payment_type_id IS NULL THEN CURRENT_DATE
                                  ELSE payment_since END",
        input.code_prefix,
        input.new_status_id,
        input.reopen_status_id,
        input.reopen_days,
        input.connection_type_id,
        input.link_down_type_id,
        input.link_down_minutes,
        input.warn_percent,
        input.payment_type_id,
        input.payment_days
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!("DELETE FROM ticket_stage_teams")
        .execute(&mut *conn)
        .await?;
    for item in &input.stage_teams {
        sqlx::query!(
            "INSERT INTO ticket_stage_teams (stage, team_id) VALUES ($1, $2)",
            item.stage.as_str(),
            item.team_id
        )
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Whether tickets go to this team at some stage of a link.
pub async fn is_stage_team(conn: &mut PgConnection, team_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM ticket_stage_teams WHERE team_id = $1) AS "exists!""#,
        team_id
    )
    .fetch_one(conn)
    .await
}
