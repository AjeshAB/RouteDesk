//! Recognising which database rule a write broke.

/// Returns the name of the violated constraint or unique index, if that is why
/// the statement failed. Lets services turn it into a helpful message.
pub fn violated_constraint(error: &sqlx::Error) -> Option<&str> {
    error.as_database_error()?.constraint()
}
