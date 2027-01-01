//! Where a team stands with its tickets.

use super::{
    MemberTickets, OpenTicket, ReportCell, ReportContent, ReportPeriod, ReportRow, ReportTable,
    TicketCounts,
};

/// Writes up the tickets that are not done, of one team or of all.
pub fn team_tickets(
    team: Option<&str>,
    period: ReportPeriod,
    counts: TicketCounts,
    members: &[MemberTickets],
    tickets: &[OpenTicket],
) -> ReportContent {
    let whose = team.map_or("all teams".to_owned(), |name| format!("the team {name}"));
    let number = ReportCell::Number;
    let text = |text: &str| ReportCell::Text(text.to_owned());
    let member_rows: Vec<_> = members
        .iter()
        .filter(|member| member.not_done > 0 || member.closed > 0)
        .map(|member| ReportRow {
            cells: vec![
                text(&member.name),
                number(member.not_done),
                number(member.late),
                number(member.closed),
            ],
            path: None,
        })
        .collect();
    let ticket_rows = tickets
        .iter()
        .map(|ticket| ReportRow {
            cells: vec![
                ReportCell::Text(format!("{} {}", ticket.code, ticket.subject)),
                text(&ticket.place),
                text(if ticket.is_late { "Late" } else { "" }),
                text(&ticket.status),
                text(&ticket.priority),
                text(if ticket.assignees.is_empty() {
                    "Nobody"
                } else {
                    &ticket.assignees
                }),
                number(ticket.age_days),
            ],
            path: Some(format!("/operations/tickets/{}", ticket.id)),
        })
        .collect();
    let member_count = member_rows.len();
    ReportContent {
        title: format!(
            "Tickets of {whose}: {} not done, {} late",
            counts.not_done(),
            counts.late
        ),
        intro: format!(
            "New and closed tickets are counted {}. Everything else is as it was when this \
             email was written.",
            period.in_words()
        ),
        figures: vec![
            ("New", number(counts.raised)),
            ("Closed", number(counts.closed)),
            ("Open", number(counts.open)),
            ("Waiting", number(counts.paused)),
            ("Late", number(counts.late)),
            ("Without anybody", number(counts.unassigned)),
        ],
        tables: vec![
            ReportTable::new(
                "By person",
                &["Person", "Not done", "Late", "Closed"],
                member_rows,
                member_count,
                "/operations/tickets",
            ),
            ReportTable::new(
                "Not done",
                &[
                    "Ticket",
                    "Place",
                    "Time",
                    "Status",
                    "Priority",
                    "Assigned to",
                    "Days old",
                ],
                ticket_rows,
                usize::try_from(counts.not_done()).unwrap_or_default(),
                "/operations/tickets",
            ),
        ],
        is_empty: counts.not_done() == 0 && counts.raised == 0 && counts.closed == 0,
    }
}
