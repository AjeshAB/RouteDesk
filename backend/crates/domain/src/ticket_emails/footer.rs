//! What every email about a ticket has in common.

/// The subject of every email about a ticket. It stays the same, so that mail
/// programs keep the conversation together, and it holds the code, so that an
/// answer finds its ticket.
pub fn email_subject(code: &str, subject: &str) -> String {
    format!("[{code}] {subject}")
}

/// Explains at the end of an email how to answer. Only what works here is offered.
#[derive(Debug, Clone, Copy)]
pub struct EmailFooter<'a> {
    /// Code of the ticket.
    pub code: &'a str,
    /// Whether RouteDesk reads the answers.
    pub reads_answers: bool,
    /// The page of the ticket, for people who can log in and see it.
    pub page: Option<&'a str>,
}

impl EmailFooter<'_> {
    /// Adds the explanation to a text.
    pub fn below(self, text: &str) -> String {
        let code = self.code;
        let answer = if self.reads_answers {
            format!("Answer this email to write in ticket {code}.")
        } else {
            "Please do not answer this email. Nobody reads the answers.".to_owned()
        };
        let page = match (self.page, self.reads_answers) {
            (Some(page), true) => format!("\nYou can also open it here: {page}"),
            (Some(page), false) => format!("\nAnswer in the ticket instead: {page}"),
            (None, _) => String::new(),
        };
        format!("{text}\n\n-- \n{answer}{page}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_only_what_works() {
        let footer = |reads_answers, page| {
            let code = "TKT-1001";
            EmailFooter {
                code,
                reads_answers,
                page,
            }
            .below("Hello")
        };
        assert!(footer(true, None).contains("Answer this email to write in ticket TKT-1001."));
        assert!(!footer(true, None).contains("open it here"));
        assert!(footer(false, Some("https://x.example")).contains("instead: https://x.example"));
        assert!(footer(false, None).contains("do not answer"));
    }
}
