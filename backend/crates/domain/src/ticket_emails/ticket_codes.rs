//! Finding the ticket that a subject names.

/// Lists everything in a subject that looks like the code of a ticket, such as
/// TKT-1042.
pub fn ticket_codes(subject: &str) -> Vec<String> {
    let words =
        subject.split(|character: char| !character.is_ascii_alphanumeric() && character != '-');
    words
        .filter(|word| {
            word.split_once('-').is_some_and(|(prefix, number)| {
                (1..=10).contains(&prefix.len())
                    && !number.is_empty()
                    && number.chars().all(|character| character.is_ascii_digit())
            })
        })
        .map(str::to_uppercase)
        .take(5)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_codes_in_a_subject() {
        assert_eq!(ticket_codes("Re: [TKT-1042] No internet"), ["TKT-1042"]);
        assert_eq!(ticket_codes("about tkt-7, please"), ["TKT-7"]);
        assert!(ticket_codes("Re: no-show on 4-Jan-2027").is_empty());
    }
}
