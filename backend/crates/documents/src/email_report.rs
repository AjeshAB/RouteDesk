//! Reports as emails, in HTML and as plain text.

use std::fmt::Write;

use domain::email_reports::{ReportCell, ReportContent, ReportTable};

use crate::format::money;

/// What stands around a report.
#[derive(Debug, Clone, Copy)]
pub struct ReportFrame<'a> {
    /// Name of the report, so that people know which one to change.
    pub name: &'a str,
    /// Address of RouteDesk, which the links start with.
    pub origin: &'a str,
}

/// A report, ready to be sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenReport {
    /// Subject of the email.
    pub subject: String,
    /// For mail programs that only show text.
    pub plain: String,
    /// For all others. Styles are written on each element, because mail programs
    /// ignore style sheets.
    pub html: String,
}

/// Writes a report.
pub fn email_report(content: &ReportContent, frame: ReportFrame<'_>) -> WrittenReport {
    WrittenReport {
        subject: content.title.clone(),
        plain: plain(content, frame),
        html: html(content, frame),
    }
}

/// A value as people read it.
fn words(cell: &ReportCell) -> String {
    match cell {
        ReportCell::Text(text) => text.clone(),
        ReportCell::Number(number) => number.to_string(),
        ReportCell::Money(amount, currency) => money(*amount, currency),
        ReportCell::Day(day) => day.format("%-d %b %Y").to_string(),
    }
}

/// Why somebody gets the email, and where to change that.
fn footer(frame: ReportFrame<'_>) -> String {
    format!(
        "RouteDesk sends the report \"{}\" by itself. Who gets it and when is set under \
         Settings > Email reports.",
        frame.name
    )
}

fn left_out(table: &ReportTable) -> String {
    format!("{} more are not in this email.", table.left_out)
}

fn plain(content: &ReportContent, frame: ReportFrame<'_>) -> String {
    let mut lines = vec![content.title.clone(), String::new(), content.intro.clone()];
    lines.push(String::new());
    for (name, value) in &content.figures {
        lines.push(format!("{name}: {}", words(value)));
    }
    for table in &content.tables {
        lines.extend([String::new(), table.title.to_uppercase()]);
        if table.rows.is_empty() {
            lines.push("Nothing to list.".to_owned());
        }
        for row in &table.rows {
            let mut values = row.cells.iter().map(words);
            let first = values.next().unwrap_or_default();
            let rest: Vec<_> = table
                .columns
                .iter()
                .skip(1)
                .zip(values)
                .filter(|(_, value)| !value.is_empty())
                .map(|(column, value)| format!("{column}: {value}"))
                .collect();
            lines.push(format!("- {first}. {}", rest.join(", ")));
        }
        if table.left_out > 0 {
            lines.push(format!(
                "{} {}{}",
                left_out(table),
                frame.origin,
                table.path
            ));
        }
    }
    lines.extend(["\n-- ".to_owned(), footer(frame)]);
    lines.join("\n")
}

/// Takes the meaning out of characters that HTML would act on. Names and subjects
/// come from customers, so nothing goes into a report without this.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

const LINK: &str = "color:#047857;text-decoration:none";

fn html(content: &ReportContent, frame: ReportFrame<'_>) -> String {
    let mut page = String::new();
    // Writing into a string cannot fail.
    let _ = write!(
        page,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width\"><title>{title}</title>\
         <base target=\"_blank\"></head>\
         <body style=\"margin:0;padding:24px 12px;background:#f3f6f4;color:#14211b;\
         font-family:-apple-system,'Segoe UI',Roboto,Helvetica,Arial,sans-serif;font-size:14px;\
         line-height:1.5\">\
         <div style=\"max-width:860px;margin:0 auto;padding:24px;background:#ffffff;\
         border:1px solid #dfe7e2;border-radius:16px\">\
         <h1 style=\"margin:0 0 8px;font-size:20px;line-height:1.3\">{title}</h1>\
         <p style=\"margin:0 0 16px;color:#55655d\">{intro}</p>",
        title = escape(&content.title),
        intro = escape(&content.intro),
    );
    for (name, value) in &content.figures {
        let _ = write!(
            page,
            "<div style=\"display:inline-block;margin:0 8px 8px 0;padding:8px 14px;\
             background:#ecf8f2;border-radius:12px\">\
             <div style=\"font-size:18px;font-weight:600\">{}</div>\
             <div style=\"color:#55655d;font-size:13px\">{}</div></div>",
            escape(&words(value)),
            escape(name),
        );
    }
    for table in &content.tables {
        write_table(&mut page, table, frame.origin);
    }
    let _ = write!(
        page,
        "<p style=\"margin:24px 0 0;padding-top:12px;border-top:1px solid #dfe7e2;\
         color:#55655d;font-size:12px\">{}</p></div></body></html>",
        escape(&footer(frame))
    );
    page
}

fn write_table(page: &mut String, table: &ReportTable, origin: &str) {
    let _ = write!(
        page,
        "<h2 style=\"margin:20px 0 6px;font-size:16px\">{}</h2>",
        escape(table.title)
    );
    if table.rows.is_empty() {
        page.push_str("<p style=\"margin:0;color:#55655d\">Nothing to list.</p>");
        return;
    }
    // Scrolls on a phone instead of squeezing the columns.
    page.push_str(
        "<div style=\"overflow-x:auto\"><table cellspacing=\"0\" cellpadding=\"0\" \
         style=\"width:100%;border-collapse:collapse;font-size:13px\"><tr>",
    );
    let first_row = &table.rows[0];
    for (column, cell) in table.columns.iter().zip(&first_row.cells) {
        let _ = write!(
            page,
            "<th style=\"padding:6px 8px;text-align:{};color:#55655d;font-weight:600;\
             border-bottom:1px solid #c9d6cf\">{}</th>",
            alignment(cell),
            escape(column)
        );
    }
    page.push_str("</tr>");
    for row in &table.rows {
        page.push_str("<tr>");
        for (index, cell) in row.cells.iter().enumerate() {
            let mut value = escape(&words(cell));
            if let Some(path) = row.path.as_ref().filter(|_| index == 0) {
                let address = escape(&format!("{origin}{path}"));
                value = format!("<a href=\"{address}\" style=\"{LINK}\">{value}</a>");
            }
            let wrap = match cell {
                ReportCell::Text(_) => "normal",
                _ => "nowrap",
            };
            let _ = write!(
                page,
                "<td style=\"padding:6px 8px;text-align:{};white-space:{wrap};\
                 vertical-align:top;border-bottom:1px solid #ebf0ed\">{value}</td>",
                alignment(cell),
            );
        }
        page.push_str("</tr>");
    }
    page.push_str("</table></div>");
    if table.left_out > 0 {
        let _ = write!(
            page,
            "<p style=\"margin:8px 0 0\">{} <a href=\"{}\" style=\"{LINK}\">See all</a></p>",
            escape(&left_out(table)),
            escape(&format!("{origin}{}", table.path)),
        );
    }
}

/// Numbers stand below each other on the right.
fn alignment(cell: &ReportCell) -> &'static str {
    match cell {
        ReportCell::Number(_) | ReportCell::Money(..) => "right",
        ReportCell::Text(_) | ReportCell::Day(_) => "left",
    }
}

#[cfg(test)]
mod tests {
    use domain::email_reports::ReportRow;

    use super::*;

    fn written(subject: &str, left_out: usize) -> WrittenReport {
        let content = ReportContent {
            title: "Overdue: 1".to_owned(),
            intro: "These are late.".to_owned(),
            figures: vec![("Overdue", ReportCell::Money(12_000_000, "INR".to_owned()))],
            tables: vec![ReportTable {
                title: "Overdue",
                columns: vec!["Invoice", "Project", "Days late"],
                rows: vec![ReportRow {
                    cells: vec![
                        ReportCell::Text("INV-1".to_owned()),
                        ReportCell::Text(subject.to_owned()),
                        ReportCell::Number(3),
                    ],
                    path: Some("/operations/invoices/1".to_owned()),
                }],
                left_out,
                path: "/operations/invoices",
            }],
            is_empty: false,
        };
        let frame = ReportFrame {
            name: "Late payers",
            origin: "https://desk.example",
        };
        email_report(&content, frame)
    }

    #[test]
    fn writes_the_same_in_text_and_html() {
        let report = written("Acme", 5);
        assert_eq!(report.subject, "Overdue: 1");
        assert!(report.plain.contains("Overdue: ₹1,20,000.00"));
        assert!(
            report
                .plain
                .contains("- INV-1. Project: Acme, Days late: 3")
        );
        assert!(report.plain.contains("5 more are not in this email."));
        assert!(
            report
                .html
                .contains("href=\"https://desk.example/operations/invoices/1\"")
        );
        assert!(report.html.contains("5 more are not in this email."));
        assert!(report.html.contains("Late payers"));
    }

    #[test]
    fn what_people_typed_never_turns_into_html() {
        let html = written("<img src=x onerror='alert(1)'>", 0).html;
        assert!(!html.contains("<img"));
        assert!(html.contains("&lt;img src=x onerror=&#39;alert(1)&#39;&gt;"));
    }
}
