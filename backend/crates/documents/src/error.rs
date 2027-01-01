//! What can go wrong while drawing.

/// A document could not be made. The cause is always a fault in the program or a
/// font, never the data.
#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
    /// A font in the program could not be read.
    #[error("a font could not be read")]
    Font,
    /// The file could not be written.
    #[error("the file could not be written: {0}")]
    Write(String),
}
