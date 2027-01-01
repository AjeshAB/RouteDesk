//! What ISPs have to be paid.

use chrono::NaiveDate;

use super::{ReportCell, ReportContent, ReportRow, ReportTable, content::sums_by_currency};
use crate::isp_payments::IspDue;

/// Writes up what is due, late payments first. `dues` are in the order of their days.
pub fn isp_payments_due(dues: Vec<IspDue>, today: NaiveDate) -> ReportContent {
    let (late, coming): (Vec<_>, Vec<_>) = dues.into_iter().partition(|due| due.is_overdue);
    let sums = |list: &[IspDue]| {
        sums_by_currency(
            list.iter()
                .map(|due| (due.net + due.tax, due.currency.as_str())),
        )
    };
    let mut figures = vec![(
        "Late payments",
        ReportCell::Number(i64::try_from(late.len()).unwrap_or(i64::MAX)),
    )];
    figures.extend(sums(&late).into_iter().map(|sum| ("Late", sum)));
    figures.extend(sums(&coming).into_iter().map(|sum| ("Coming", sum)));
    let mut tables = Vec::new();
    for (title, list) in [("Late", &late), ("Coming", &coming)] {
        if !list.is_empty() {
            tables.push(table(title, list));
        }
    }
    ReportContent {
        title: format!(
            "ISP payments on {}: {} late, {} coming",
            today.format("%-d %b %Y"),
            late.len(),
            coming.len()
        ),
        intro: "Worked out from the costs of the links, with the tax that the ISP will probably \
                add. Record a payment to take it off this list."
            .to_owned(),
        figures,
        is_empty: tables.is_empty(),
        tables,
    }
}

fn table(title: &'static str, dues: &[IspDue]) -> ReportTable {
    let rows = dues
        .iter()
        .map(|due| {
            let place = match &due.location_name {
                Some(location) => format!("{}, {location}", due.project_name),
                None => due.project_name.clone(),
            };
            ReportRow {
                cells: vec![
                    ReportCell::Text(due.isp_name.clone().unwrap_or("No ISP".to_owned())),
                    ReportCell::Text(due.description.clone()),
                    ReportCell::Text(place),
                    ReportCell::optional(due.link_code.as_deref()),
                    ReportCell::Day(due.due_on),
                    ReportCell::Money(due.net + due.tax, due.currency.clone()),
                ],
                path: Some(match due.link_id {
                    Some(id) => format!("/operations/links/{id}"),
                    None => "/operations/isp-payments".to_owned(),
                }),
            }
        })
        .collect();
    ReportTable::new(
        title,
        &["ISP", "For", "Place", "Link", "Due on", "With tax"],
        rows,
        dues.len(),
        "/operations/isp-payments",
    )
}
