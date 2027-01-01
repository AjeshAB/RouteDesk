//! What a person says about a file.

use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{FileAudience, FileFormat};
use crate::shared::{DomainError, Validator, tidy, tidy_required};

/// Name and description of a file. Only the name and audience are required.
#[derive(Debug, Clone, Deserialize, ToSchema, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FileInput {
    /// Name with its ending, such as `rack.jpg`.
    pub name: String,
    /// What it is, from the list of file types.
    pub type_id: Option<Uuid>,
    /// Who gets to see it.
    pub audience: FileAudience,
    /// A remark. Everyone who sees the file sees it.
    pub note: Option<String>,
}

impl FileInput {
    /// Cleans and checks the input for a file of this format.
    pub fn checked(self, format: FileFormat) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            note: tidy(self.note),
            ..self
        };
        let ending = format.endings().first().copied().unwrap_or_default();
        Validator::default()
            .text("name", &input.name, 200)
            .check(
                "name",
                !input
                    .name
                    .contains(|c: char| c.is_control() || matches!(c, '/' | '\\')),
                "A name cannot hold slashes.",
            )
            .check(
                "name",
                format.fits_name(&input.name),
                &format!("Keep the ending .{ending}, so that the file opens in the right program."),
            )
            .optional_text("note", input.note.as_ref(), 500)
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_keep_their_ending_and_hold_no_path() {
        let check = |name: &str| {
            FileInput {
                name: name.to_owned(),
                type_id: None,
                audience: FileAudience::Staff,
                note: None,
            }
            .checked(FileFormat::Jpeg)
        };
        assert_eq!(check(" Rack.jpeg ").unwrap().name, "Rack.jpeg");
        for wrong in ["Rack", "Rack.pdf", "../Rack.jpg", "a\nb.jpg", ""] {
            assert!(check(wrong).is_err(), "{wrong:?}");
        }
    }
}
