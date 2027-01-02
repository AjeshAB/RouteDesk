//! How long sessions last, and when repeated login failures are stopped.

use chrono::{DateTime, Duration, Utc};

/// How long a session stays valid.
///
/// Using a session renews it: only `idle` counts from the last request. The
/// overall limit is fixed at login.
#[derive(Debug, Clone, Copy)]
pub struct SessionPolicy {
    /// Longest time without a request.
    pub idle: Duration,
    /// Longest time overall.
    pub max_age: Duration,
}

impl SessionPolicy {
    /// Builds the policy from the settings' units.
    pub fn new(idle_hours: u32, max_days: u32) -> Self {
        Self {
            idle: Duration::hours(i64::from(idle_hours)),
            max_age: Duration::days(i64::from(max_days)),
        }
    }

    /// When a session that starts now must end.
    pub fn expires_at(self, now: DateTime<Utc>) -> DateTime<Utc> {
        now + self.max_age
    }

    /// Sessions last used before this moment have ended.
    pub fn idle_cutoff(self, now: DateTime<Utc>) -> DateTime<Utc> {
        now - self.idle
    }
}

/// Recent failed logins, counted from three angles.
#[derive(Debug, Clone, Copy)]
pub struct LoginAttempts {
    /// For this email from this IP address.
    pub for_email_and_ip: i64,
    /// For this email from anywhere.
    pub for_email: i64,
    /// From this IP address for any email.
    pub for_ip: i64,
}

impl LoginAttempts {
    /// How far back failures count.
    pub const WINDOW_MINUTES: i64 = 15;

    /// Whether to refuse further attempts for now.
    ///
    /// The limit for one person at one place is low. The other two are higher,
    /// so that a stranger cannot easily lock someone out and an office sharing
    /// one address is not blocked by a few mistakes.
    pub fn is_blocked(self) -> bool {
        self.for_email_and_ip >= 5 || self.for_email >= 50 || self.for_ip >= 50
    }

    /// The counts without the attempt being made, which is recorded before
    /// counting so that attempts made at the same time see each other.
    #[must_use]
    pub fn before_this_one(self) -> Self {
        Self {
            for_email_and_ip: (self.for_email_and_ip - 1).max(0),
            for_email: (self.for_email - 1).max(0),
            for_ip: (self.for_ip - 1).max(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_each_kind_of_guessing() {
        let calm = LoginAttempts {
            for_email_and_ip: 4,
            for_email: 49,
            for_ip: 49,
        };
        assert!(!calm.is_blocked());
        assert!(
            LoginAttempts {
                for_email_and_ip: 5,
                ..calm
            }
            .is_blocked()
        );
        assert!(
            LoginAttempts {
                for_email: 50,
                ..calm
            }
            .is_blocked()
        );
        assert!(LoginAttempts { for_ip: 50, ..calm }.is_blocked());
    }

    #[test]
    fn leaves_out_the_attempt_being_made() {
        let counted = LoginAttempts {
            for_email_and_ip: 5,
            for_email: 1,
            for_ip: 0,
        }
        .before_this_one();
        assert_eq!(counted.for_email_and_ip, 4);
        assert_eq!(counted.for_email, 0);
        assert_eq!(counted.for_ip, 0);
        assert!(!counted.is_blocked());
    }
}
