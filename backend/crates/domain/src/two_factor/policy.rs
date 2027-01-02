//! Limits of two-step sign-in.

/// Backup codes given out at a time.
pub const BACKUP_CODE_COUNT: usize = 10;

/// How long a correct password waits for its code. Long enough to find the
/// phone, short enough that a forgotten login page is soon useless.
pub const CHALLENGE_MINUTES: i64 = 10;

/// Recent wrong codes of one person.
#[derive(Debug, Clone, Copy)]
pub struct CodeAttempts {
    /// Wrong codes within [`Self::WINDOW_MINUTES`].
    pub recent: i64,
}

impl CodeAttempts {
    /// How far back wrong codes count.
    pub const WINDOW_MINUTES: i64 = 15;

    /// Wrong codes allowed within the window.
    ///
    /// A six-digit code has a million values and three of them count at any
    /// moment, so five tries a quarter of an hour give a guesser almost nothing.
    /// They are counted per person, however many logins the guesser starts.
    pub const LIMIT: i64 = 5;

    /// Whether to refuse further codes for now.
    pub fn is_blocked(self) -> bool {
        self.recent >= Self::LIMIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_from_the_fifth_wrong_code() {
        assert!(!CodeAttempts { recent: 4 }.is_blocked());
        assert!(CodeAttempts { recent: 5 }.is_blocked());
    }
}
