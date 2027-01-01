//! What teams and people did with tickets.

use super::{
    MemberTickets, ReportCell, ReportContent, ReportPeriod, ReportRow, ReportTable, TeamTickets,
    TicketCounts,
};

/// Writes up what happened in a period, by team and by person.
pub fn ticket_activity(
    team: Option<&str>,
    period: ReportPeriod,
    teams: &[TeamTickets],
    members: &[MemberTickets],
) -> ReportContent {
    let number = ReportCell::Number;
    let total: TicketCounts = teams.iter().map(|team| team.counts).sum();
    let team_rows: Vec<_> = teams
        .iter()
        .map(|team| ReportRow {
            cells: vec![
                ReportCell::Text(team.name.clone().unwrap_or("No team".to_owned())),
                number(team.counts.raised),
                number(team.counts.closed),
                ReportCell::Text(team.counts.on_time()),
                number(team.counts.not_done()),
                number(team.counts.late),
            ],
            path: None,
        })
        .collect();
    let member_rows: Vec<_> = members
        .iter()
        .map(|member| ReportRow {
            cells: vec![
                ReportCell::Text(member.name.clone()),
                number(member.closed),
                number(member.entries),
                number(member.not_done),
                number(member.late),
            ],
            path: None,
        })
        .collect();
    let (team_count, member_count) = (team_rows.len(), member_rows.len());
    let whose = team.map_or(String::new(), |name| format!(" of the team {name}"));
    let mut figures = vec![
        ("New", number(total.raised)),
        ("Closed", number(total.closed)),
    ];
    if total.closed_with_target > 0 {
        figures.push(("Closed on time", ReportCell::Text(total.on_time())));
    }
    figures.push(("Not done now", number(total.not_done())));
    figures.push(("Late now", number(total.late)));
    ReportContent {
        title: format!("Ticket activity{whose} {}", period.in_words()),
        intro: "A ticket that several people work on counts for each of them. Tickets without a \
                time target are left out of \"on time\"."
            .to_owned(),
        figures,
        tables: vec![
            ReportTable::new(
                "By team",
                &["Team", "New", "Closed", "On time", "Not done", "Late"],
                team_rows,
                team_count,
                "/operations/tickets",
            ),
            ReportTable::new(
                "By person",
                &["Person", "Closed", "Timeline entries", "Not done", "Late"],
                member_rows,
                member_count,
                "/operations/tickets",
            ),
        ],
        is_empty: total.raised == 0
            && total.closed == 0
            && members.iter().all(|member| member.entries == 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_teams_and_works_out_what_was_on_time() {
        let team = |name: Option<&str>, closed, on_time| TeamTickets {
            name: name.map(str::to_owned),
            counts: TicketCounts {
                raised: 1,
                closed,
                closed_with_target: closed,
                closed_on_time: on_time,
                ..TicketCounts::default()
            },
        };
        let period = ReportPeriod {
            from: "2027-01-02".parse().unwrap(),
            to: "2027-01-03".parse().unwrap(),
        };
        let teams = [team(Some("Network"), 3, 3), team(None, 1, 0)];
        let report = ticket_activity(None, period, &teams, &[]);
        assert_eq!(
            report.title,
            "Ticket activity from 2 Jan 2027 to 3 Jan 2027"
        );
        assert_eq!(report.figures[1], ("Closed", ReportCell::Number(4)));
        assert_eq!(report.figures[2].1, ReportCell::Text("75%".to_owned()));
        assert!(!report.is_empty);
        assert!(ticket_activity(None, period, &[], &[]).is_empty);
    }
}
