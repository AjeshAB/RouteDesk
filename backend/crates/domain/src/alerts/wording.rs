//! Filling in the words of a message.

/// Every placeholder that a message can use.
pub(super) const PLACEHOLDERS: [&str; 8] = [
    "project", "location", "link", "isp", "what", "date", "when", "amount",
];

/// Finds the first placeholder that does not exist, such as `{site}`.
pub(super) fn unknown_placeholder(text: &str) -> Option<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .find(|name| !PLACEHOLDERS.contains(name))
}

/// Replaces placeholders with their values. A line whose placeholders are all
/// empty is left out: a project's contract has no "Link:" to show.
pub(super) fn fill_in(text: &str, value_of: impl Fn(&str) -> String) -> String {
    let lines = text.lines().filter_map(|line| {
        let mut filled = line.to_owned();
        let (mut used, mut empty) = (0, 0);
        for name in PLACEHOLDERS {
            let placeholder = format!("{{{name}}}");
            if line.contains(&placeholder) {
                let value = value_of(name);
                used += 1;
                empty += usize::from(value.is_empty());
                filled = filled.replace(&placeholder, &value);
            }
        }
        (used == 0 || empty < used).then_some(filled)
    });
    lines.collect::<Vec<_>>().join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_in_values_and_drops_lines_without_any() {
        let text = "{what} ends {when}.\n\nProject: {project}\nLink: {link}, {isp}";
        let filled = fill_in(text, |name| match name {
            "what" => "Contract".to_owned(),
            "when" => "in 7 days".to_owned(),
            "project" => "Acme {link}".to_owned(),
            _ => String::new(),
        });
        assert_eq!(filled, "Contract ends in 7 days.\n\nProject: Acme {link}");
    }

    #[test]
    fn finds_placeholders_that_do_not_exist() {
        assert_eq!(unknown_placeholder("At {location}: {site}"), Some("site"));
        assert_eq!(unknown_placeholder("Brace { and {isp}"), None);
    }
}
