//! The `work_calendars` table and the `holidays` of each.

use domain::work_calendars::{Holiday, WorkCalendar, WorkCalendarInput, WorkHours};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

/// Lists every calendar, by name.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<WorkCalendar>> {
    let rows = sqlx::query!(
        r#"SELECT id, name, time_zone, is_always, hours AS "hours: Json<Vec<WorkHours>>",
                  (SELECT coalesce(json_agg(json_build_object('day', day, 'name', holidays.name)
                                            ORDER BY day), '[]')
                   FROM holidays WHERE calendar_id = work_calendars.id)
                      AS "holidays!: Json<Vec<Holiday>>"
           FROM work_calendars ORDER BY lower(name)"#
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| WorkCalendar {
            id: row.id,
            input: WorkCalendarInput {
                name: row.name,
                time_zone: row.time_zone,
                is_always: row.is_always,
                hours: row.hours.0,
                holidays: row.holidays.0,
            },
        })
        .collect())
}

/// Stores a new calendar.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &WorkCalendarInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO work_calendars (id, name, time_zone, is_always, hours)
         VALUES ($1, $2, $3, $4, $5)",
        id,
        input.name,
        input.time_zone,
        input.is_always,
        Json(&input.hours) as _
    )
    .execute(&mut *conn)
    .await?;
    replace_holidays(conn, id, &input.holidays).await
}

/// Stores a changed calendar.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &WorkCalendarInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_calendars SET name = $2, time_zone = $3, is_always = $4, hours = $5
         WHERE id = $1",
        id,
        input.name,
        input.time_zone,
        input.is_always,
        Json(&input.hours) as _
    )
    .execute(&mut *conn)
    .await?;
    replace_holidays(conn, id, &input.holidays).await
}

/// Removes a calendar with its holidays. Fails while a target uses it.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM work_calendars WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

async fn replace_holidays(
    conn: &mut PgConnection,
    calendar_id: Uuid,
    holidays: &[Holiday],
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM holidays WHERE calendar_id = $1", calendar_id)
        .execute(&mut *conn)
        .await?;
    let days: Vec<_> = holidays.iter().map(|holiday| holiday.day).collect();
    let names: Vec<_> = holidays
        .iter()
        .map(|holiday| holiday.name.clone())
        .collect();
    sqlx::query!(
        "INSERT INTO holidays (calendar_id, day, name)
         SELECT $1, * FROM unnest($2::date[], $3::text[])",
        calendar_id,
        &days,
        &names
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Minutes that the time at the office is ahead of UTC, for everything that
/// happens by itself and still needs to know what day it is. The office is where
/// the oldest calendar counts.
pub async fn office_utc_offset(conn: &mut PgConnection) -> sqlx::Result<i32> {
    let minutes = sqlx::query_scalar!(
        r#"SELECT (extract(epoch FROM (now() AT TIME ZONE time_zone)
                      - (now() AT TIME ZONE 'UTC')) / 60)::integer AS "minutes!"
           FROM work_calendars ORDER BY created_at, name LIMIT 1"#
    )
    .fetch_optional(conn)
    .await?;
    Ok(minutes.unwrap_or(0))
}
