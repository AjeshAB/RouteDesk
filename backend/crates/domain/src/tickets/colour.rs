//! Colours of statuses and priorities.

use crate::shared::stored_enum;

stored_enum! {
    /// A colour to tell statuses and priorities apart. The screens decide on the
    /// exact shade, so that text on it stays readable.
    pub enum TicketColour {
        /// Grey.
        Grey = "grey",
        /// Blue.
        Blue = "blue",
        /// Purple.
        Purple = "purple",
        /// Teal.
        Teal = "teal",
        /// Green.
        Green = "green",
        /// Amber.
        Amber = "amber",
        /// Red.
        Red = "red",
        /// Pink.
        Pink = "pink",
    }
}
