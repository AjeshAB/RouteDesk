//! The `isp_payment_lines` table: what a payment was for.

use chrono::NaiveDate;
use domain::isp_payments::{IspPaymentLine, IspPaymentLineInput, PaidPeriod};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists the lines of a payment in their order.
pub async fn list(conn: &mut PgConnection, payment_id: Uuid) -> sqlx::Result<Vec<IspPaymentLine>> {
    let rows = sqlx::query!(
        r#"SELECT lines.id, coalesce(charges.description, types.label) AS "description!",
                  projects.id AS "project_id!", charges.link_id,
                  concat_ws(', ', projects.name, locations.name, links.code) AS "place!",
                  lines.due_on, lines.charge_id, lines.period_start, lines.period_end,
                  lines.net, lines.tax
           FROM isp_payment_lines AS lines
           JOIN charges ON charges.id = lines.charge_id
           JOIN list_options AS types ON types.id = charges.type_id
           LEFT JOIN links ON links.id = charges.link_id
           LEFT JOIN locations ON locations.id = coalesce(charges.location_id, links.location_id)
           JOIN projects ON projects.id = coalesce(charges.project_id, locations.project_id)
           WHERE lines.payment_id = $1
           ORDER BY lines.position"#,
        payment_id
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| IspPaymentLine {
            id: row.id,
            description: row.description,
            project_id: row.project_id,
            link_id: row.link_id,
            place: row.place,
            due_on: row.due_on,
            details: IspPaymentLineInput {
                period: PaidPeriod {
                    charge_id: row.charge_id,
                    period_start: row.period_start,
                    period_end: row.period_end,
                },
                net: row.net,
                tax: row.tax,
            },
        })
        .collect())
}

/// Adds a line. Fails if its period was settled already.
pub async fn insert(
    conn: &mut PgConnection,
    payment_id: Uuid,
    position: i32,
    due_on: NaiveDate,
    line: &IspPaymentLineInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO isp_payment_lines
             (id, payment_id, position, charge_id, period_start, period_end, due_on, net, tax,
              holds_period)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, TRUE)",
        Uuid::now_v7(),
        payment_id,
        position,
        line.period.charge_id,
        line.period.period_start,
        line.period.period_end,
        due_on,
        line.net,
        line.tax
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Changes the days and amounts of a line, which then settles its period.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    due_on: NaiveDate,
    line: &IspPaymentLineInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isp_payment_lines
         SET period_start = $2, period_end = $3, due_on = $4, net = $5, tax = $6,
             holds_period = TRUE
         WHERE id = $1",
        id,
        line.period.period_start,
        line.period.period_end,
        due_on,
        line.net,
        line.tax
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Gives the periods of a payment back, so that they can be paid again.
pub async fn release(conn: &mut PgConnection, payment_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE isp_payment_lines SET holds_period = FALSE WHERE payment_id = $1",
        payment_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
