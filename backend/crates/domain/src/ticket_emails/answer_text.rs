//! Finding what somebody wrote in an email that quotes older ones.

/// Longest text that is kept, as for everything in a timeline.
const MAX_TEXT: usize = 10_000;

/// Takes off what an email quotes below the new text, and shortens a very long one.
///
/// Mail programs mark quotes in many ways and languages. What is not recognised
/// stays: too much text is better than a missing sentence.
pub fn answer_text(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let end = (0..lines.len())
        .find(|index| starts_quote(&lines, *index))
        .unwrap_or(lines.len());
    let answer = lines.get(..end).unwrap_or_default().join("\n");
    let answer = answer.trim();
    // Somebody who writes below or between the quotes would lose everything.
    whole_text(if answer.is_empty() { text } else { answer })
}

/// Shortens a very long email. Used for new tickets, which may be about a message
/// that somebody passes on.
pub fn whole_text(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= MAX_TEXT {
        return text.to_owned();
    }
    let kept: String = text.chars().take(MAX_TEXT - 1).collect();
    format!("{kept}…")
}

/// Whether everything from this line on is a quote.
fn starts_quote(lines: &[&str], index: usize) -> bool {
    let line = lines.get(index).map_or("", |line| line.trim());
    let next = |offset: usize| lines.get(index + offset).map_or("", |line| line.trim());
    // "On Mon, 4 Jan 2027 at 10:00, Support <support@example.com> wrote:", which can
    // be spread over several lines.
    let introduction = [line, next(1), next(2)];
    let is_introduction = line.starts_with("On ")
        && (0..3).any(|last| {
            introduction
                .get(last)
                .is_some_and(|it| it.ends_with("wrote:"))
                && introduction.iter().take(last + 1).all(|it| !it.is_empty())
        });
    // Outlook repeats the header of the older message.
    let is_header = (line.starts_with("From:") || line.starts_with("*From:*"))
        && (1..4).any(|offset| {
            let line = next(offset).trim_start_matches('*');
            line.starts_with("Sent:") || line.starts_with("Date:")
        });
    let is_divider = line.starts_with("-----Original Message-----")
        || line.starts_with("---------- Forwarded message")
        || line.len() >= 30 && line.chars().all(|character| character == '_');
    let is_quoted_to_the_end = line.starts_with('>')
        && lines
            .iter()
            .skip(index)
            .all(|line| line.trim().is_empty() || line.trim().starts_with('>'));
    // A forwarded message is what it is about, so its text stays.
    let is_forwarded = line.starts_with("---------- Forwarded message");
    (is_introduction || is_header || is_divider || is_quoted_to_the_end) && !is_forwarded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_off_quotes_of_common_mail_programs() {
        for quote in [
            "On Mon, 4 Jan 2027 at 10:00, Support <s@example.com> wrote:\n> Is it back?",
            "On Mon, 4 Jan 2027 at 10:00, Acme Support\n<support@example.com> wrote:\n\n> Hi",
            "From: Support\nSent: Monday, 4 January 2027\nTo: Ravi\n\nIs it back?",
            "-----Original Message-----\nFrom: Support",
            "________________________________\nFrom: Support",
            "> Is it back?\n>\n> Thanks",
        ] {
            let text = format!("Yes, it works.\n\nRavi\n\n{quote}\n");
            assert_eq!(answer_text(&text), "Yes, it works.\n\nRavi", "{quote}");
        }
    }

    #[test]
    fn keeps_what_could_be_an_answer() {
        for text in [
            "On Monday it was down.\nFrom: the router to the switch",
            "> Is it back?\nYes\n> Since when?\nToday",
            "> Everything is quoted",
            "---------- Forwarded message\nFrom: Jio\nDate: today\n\nRoad works",
        ] {
            let kept = answer_text(text);
            assert!(kept.contains(text.lines().next().unwrap()), "{kept}");
            assert!(!kept.is_empty());
        }
        assert_eq!(answer_text("> a\nYes\n> b\nToday"), "> a\nYes\n> b\nToday");
    }

    #[test]
    fn shortens_very_long_texts() {
        assert_eq!(answer_text(&"é".repeat(20_000)).chars().count(), MAX_TEXT);
    }
}
