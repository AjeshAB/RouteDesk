//! Invoices that customers have to pay.

use chrono::NaiveDate;

use super::{ReportCell, ReportContent, ReportRow, ReportTable, content::sums_by_currency};
use crate::{invoices::Invoice, shared::add_days};

/// Writes up issued invoices that are late or fall due within `days_ahead` days.
pub fn unpaid_invoices(
    mut invoices: Vec<Invoice>,
    today: NaiveDate,
    days_ahead: u32,
) -> ReportContent {
    let until = add_days(today, i64::from(days_ahead));
    // Due today is not late yet, and "0 days ahead" still has to mention it.
    invoices.retain(|invoice| invoice.open > 0 && invoice.due_on.is_some_and(|day| day <= until));
    invoices.sort_by_key(|invoice| invoice.due_on);
    let (late, coming): (Vec<_>, Vec<_>) = invoices
        .into_iter()
        .partition(|invoice| invoice.due_on.is_some_and(|day| day < today));

    let mut figures = vec![("Overdue invoices", ReportCell::Number(count(&late)))];
    let sums = |list: &[Invoice]| {
        sums_by_currency(list.iter().map(|item| (item.open, item.currency.as_str())))
    };
    figures.extend(sums(&late).into_iter().map(|sum| ("Overdue", sum)));
    figures.extend(sums(&coming).into_iter().map(|sum| ("Due soon", sum)));

    let mut tables = vec![table("Overdue", "Days late", &late, today)];
    if !coming.is_empty() {
        tables.push(table("Due soon", "Days left", &coming, today));
    }
    ReportContent {
        title: format!(
            "Overdue customer invoices on {}: {}",
            today.format("%-d %b %Y"),
            late.len()
        ),
        intro: "These invoices are not fully paid. The amounts are what is left to pay, with tax."
            .to_owned(),
        figures,
        is_empty: late.is_empty() && coming.is_empty(),
        tables,
    }
}

fn count(invoices: &[Invoice]) -> i64 {
    i64::try_from(invoices.len()).unwrap_or(i64::MAX)
}

fn table(
    title: &'static str,
    days: &'static str,
    invoices: &[Invoice],
    today: NaiveDate,
) -> ReportTable {
    let rows = invoices
        .iter()
        .filter_map(|invoice| {
            let due_on = invoice.due_on?;
            Some(ReportRow {
                cells: vec![
                    ReportCell::optional(invoice.number.as_deref()),
                    ReportCell::Text(invoice.project_name.clone()),
                    ReportCell::Day(due_on),
                    ReportCell::Number((due_on - today).num_days().abs()),
                    ReportCell::Money(invoice.open, invoice.currency.clone()),
                ],
                path: Some(format!("/operations/invoices/{}", invoice.id)),
            })
        })
        .collect();
    ReportTable::new(
        title,
        &["Invoice", "Project", "Due on", days, "Left to pay"],
        rows,
        invoices.len(),
        "/operations/invoices",
    )
}
