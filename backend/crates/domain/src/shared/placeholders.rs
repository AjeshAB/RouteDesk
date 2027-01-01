//! Filling in the words of a prepared text.

/// Finds the first placeholder that is not known, such as `{site}`.
pub fn unknown_placeholder<'a>(text: &'a str, known: &[&str]) -> Option<&'a str> {
    text.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .find(|name| !known.contains(name))
}

/// Replaces placeholders with their values. A line whose placeholders are all
/// empty is left out: a project's contract has no "Link:" to show.
pub fn fill_in(text: &str, known: &[&str], value_of: impl Fn(&str) -> String) -> String {
    let lines = text.lines().filter_map(|line| {
        let mut filled = line.to_owned();
        let (mut used, mut empty) = (0, 0);
        for name in known {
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

/// Says which placeholders there are, for somebody who used another one.
pub fn explain_placeholder(unknown: &str, known: &[&str]) -> String {
    format!(
        "{{{unknown}}} is not known. Use {{{}}}.",
        known.join("}, {")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [&str; 5] = ["project", "link", "isp", "what", "when"];

    #[test]
    fn fills_in_values_and_drops_lines_without_any() {
        let text = "{what} ends {when}.\n\nProject: {project}\nLink: {link}, {isp}";
        let filled = fill_in(text, &KNOWN, |name| match name {
            "what" => "Contract".to_owned(),
            "when" => "in 7 days".to_owned(),
            "project" => "Acme {link}".to_owned(),
            _ => String::new(),
        });
        assert_eq!(filled, "Contract ends in 7 days.\n\nProject: Acme {link}");
    }

    #[test]
    fn finds_placeholders_that_do_not_exist() {
        let unknown = |text| unknown_placeholder(text, &KNOWN);
        assert_eq!(unknown("At {project}: {site}"), Some("site"));
        assert_eq!(unknown("Brace { and {isp}"), None);
    }
}
