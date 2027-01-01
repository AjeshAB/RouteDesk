//! The `expenses` table.

use chrono::NaiveDate;
use domain::{
    expenses::{
        Expense, ExpenseFilter, ExpenseInput, ExpenseSummary, ExpenseTotal, ExpenseTypeTotal,
    },
    shared::PageRequest,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// Turns a row of one of the queries below into an expense.
macro_rules! expense_from {
    ($row:expr) => {{
        let row = $row;
        Ok::<_, sqlx::Error>(Expense {
            id: row.id,
            type_name: row.type_name,
            location_name: row.location_name,
            project_id: row.project_id,
            project_name: row.project_name,
            file_count: row.file_count,
            created_by_name: row.created_by_name,
            created_at: row.created_at,
            details: ExpenseInput {
                kind: parse_stored(&row.kind)?,
                location_id: row.location_id,
                type_id: row.type_id,
                spent_on: row.spent_on,
                description: row.description,
                currency: row.currency,
                amount: row.amount,
                paid_to: row.paid_to,
                method: parse_stored(&row.method)?,
                reference: row.reference,
            },
        })
    }};
}

/// Lists expenses, newest first, and counts how many there are on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &ExpenseFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Expense>, i64)> {
    let rows = sqlx::query!(
        r#"SELECT expenses.id, expenses.kind, expenses.location_id, expenses.type_id,
                  expenses.spent_on, expenses.description, expenses.currency, expenses.amount,
                  expenses.paid_to, expenses.method, expenses.reference, expenses.created_at,
                  types.label AS type_name, locations.name AS "location_name?",
                  projects.id AS "project_id?", projects.name AS "project_name?",
                  users.full_name AS "created_by_name?",
                  (SELECT count(*) FROM files WHERE expense_id = expenses.id) AS "file_count!",
                  count(*) OVER () AS "matches!"
           FROM expenses
           JOIN list_options AS types ON types.id = expenses.type_id
           LEFT JOIN locations ON locations.id = expenses.location_id
           LEFT JOIN projects ON projects.id = locations.project_id
           LEFT JOIN users ON users.id = expenses.created_by
           WHERE expenses.kind = $1
             AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', expenses.description,
                      expenses.paid_to, expenses.reference, locations.name, projects.name)),
                      lower($2)) > 0)
             AND ($3::uuid IS NULL OR expenses.type_id = $3)
             AND ($4::uuid IS NULL OR projects.id = $4)
             AND ($5::uuid IS NULL OR locations.id = $5)
             AND ($6::date IS NULL OR expenses.spent_on >= $6)
             AND ($7::date IS NULL OR expenses.spent_on <= $7)
           ORDER BY expenses.spent_on DESC, expenses.created_at DESC, expenses.id
           LIMIT $8 OFFSET $9"#,
        filter.kind.as_str(),
        filter.search,
        filter.type_id,
        filter.project_id,
        filter.location_id,
        filter.from,
        filter.to,
        page.limit(),
        page.offset()
    )
    .fetch_all(conn)
    .await?;
    let total = rows.first().map_or(0, |row| row.matches);
    let expenses = rows
        .into_iter()
        .map(|row| expense_from!(row))
        .collect::<sqlx::Result<_>>()?;
    Ok((expenses, total))
}

/// Loads one expense.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Expense>> {
    let row = sqlx::query!(
        r#"SELECT expenses.id, expenses.kind, expenses.location_id, expenses.type_id,
                  expenses.spent_on, expenses.description, expenses.currency, expenses.amount,
                  expenses.paid_to, expenses.method, expenses.reference, expenses.created_at,
                  types.label AS type_name, locations.name AS "location_name?",
                  projects.id AS "project_id?", projects.name AS "project_name?",
                  users.full_name AS "created_by_name?",
                  (SELECT count(*) FROM files WHERE expense_id = expenses.id) AS "file_count!"
           FROM expenses
           JOIN list_options AS types ON types.id = expenses.type_id
           LEFT JOIN locations ON locations.id = expenses.location_id
           LEFT JOIN projects ON projects.id = locations.project_id
           LEFT JOIN users ON users.id = expenses.created_by
           WHERE expenses.id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await?;
    row.map(|row| expense_from!(row)).transpose()
}

/// Adds up the expenses that match. `year_start` is the first day of the financial
/// year that `today` is in.
pub async fn summarise(
    conn: &mut PgConnection,
    filter: &ExpenseFilter,
    today: NaiveDate,
    year_start: NaiveDate,
) -> sqlx::Result<ExpenseSummary> {
    // By type first, so that the sums of a currency are those of its types.
    let rows = sqlx::query!(
        r#"SELECT expenses.type_id, types.label AS type_name, expenses.currency,
                  coalesce(sum(amount) FILTER (WHERE ($6::date IS NULL OR spent_on >= $6)
                                                 AND ($7::date IS NULL OR spent_on <= $7)),
                           0)::bigint AS "listed!",
                  coalesce(sum(amount) FILTER (WHERE spent_on >= date_trunc('month', $8::date)
                                                 AND spent_on <= $8), 0)::bigint AS "this_month!",
                  coalesce(sum(amount) FILTER (
                      WHERE spent_on >= date_trunc('month', $8::date) - interval '1 month'
                        AND spent_on < date_trunc('month', $8::date)), 0)::bigint AS "last_month!",
                  coalesce(sum(amount) FILTER (WHERE spent_on BETWEEN $9 AND $8),
                           0)::bigint AS "this_year!"
           FROM expenses
           JOIN list_options AS types ON types.id = expenses.type_id
           LEFT JOIN locations ON locations.id = expenses.location_id
           LEFT JOIN projects ON projects.id = locations.project_id
           WHERE expenses.kind = $1
             AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', expenses.description,
                      expenses.paid_to, expenses.reference, locations.name, projects.name)),
                      lower($2)) > 0)
             AND ($3::uuid IS NULL OR expenses.type_id = $3)
             AND ($4::uuid IS NULL OR projects.id = $4)
             AND ($5::uuid IS NULL OR locations.id = $5)
           GROUP BY expenses.type_id, types.label, expenses.currency
           ORDER BY expenses.currency, 4 DESC, types.label"#,
        filter.kind.as_str(),
        filter.search,
        filter.type_id,
        filter.project_id,
        filter.location_id,
        filter.from,
        filter.to,
        today,
        year_start
    )
    .fetch_all(conn)
    .await?;
    let mut summary = ExpenseSummary {
        totals: Vec::new(),
        types: Vec::new(),
    };
    for row in rows {
        // Sorted by currency, so its sums are the last ones.
        if summary
            .totals
            .last()
            .is_none_or(|total: &ExpenseTotal| total.currency != row.currency)
        {
            summary.totals.push(ExpenseTotal {
                currency: row.currency.clone(),
                listed: 0,
                this_month: 0,
                last_month: 0,
                this_year: 0,
            });
        }
        if let Some(total) = summary.totals.last_mut() {
            total.listed += row.listed;
            total.this_month += row.this_month;
            total.last_month += row.last_month;
            total.this_year += row.this_year;
        }
        if row.listed > 0 {
            summary.types.push(ExpenseTypeTotal {
                type_id: row.type_id,
                type_name: row.type_name,
                currency: row.currency,
                amount: row.listed,
            });
        }
    }
    Ok(summary)
}

/// Stores a new expense.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &ExpenseInput,
    created_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO expenses
             (id, kind, location_id, type_id, spent_on, description, currency, amount, paid_to,
              method, reference, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        id,
        input.kind.as_str(),
        input.location_id,
        input.type_id,
        input.spent_on,
        input.description,
        input.currency,
        input.amount,
        input.paid_to,
        input.method.as_str(),
        input.reference,
        created_by
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed expense. Its kind stays.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &ExpenseInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE expenses
         SET location_id = $2, type_id = $3, spent_on = $4, description = $5, currency = $6,
             amount = $7, paid_to = $8, method = $9, reference = $10
         WHERE id = $1",
        id,
        input.location_id,
        input.type_id,
        input.spent_on,
        input.description,
        input.currency,
        input.amount,
        input.paid_to,
        input.method.as_str(),
        input.reference
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes an expense with its files.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM expenses WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
