//! Finding what a person typed in a list of choices.

/// Most choices that a message names.
const MAX_NAMED: usize = 8;

/// Finds an option, whether or not capitals match. Returns its proper spelling,
/// or a message that says what can be chosen.
pub(super) fn find_choice(options: &[String], typed: &str) -> Result<String, String> {
    let wanted = typed.to_lowercase();
    options
        .iter()
        .find(|option| option.to_lowercase() == wanted)
        .cloned()
        .ok_or_else(|| {
            let advice = match options.len() {
                0 => "There is nothing to choose from yet.".to_owned(),
                1..=MAX_NAMED => format!("Use one of these: {}.", options.join(", ")),
                _ => "Use a name from the template's list.".to_owned(),
            };
            format!("RouteDesk does not know “{typed}”. {advice}")
        })
}
