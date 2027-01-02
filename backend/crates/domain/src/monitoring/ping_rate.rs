//! How many pings the monitoring program sends per second, for all links
//! together.

use std::{fmt, str::FromStr, time::Duration};

use super::PINGS_PER_CHECK;

/// Pings per second for all links together, and so how fast a round goes.
///
/// A round of `n` links takes about `n × 10 / rate` seconds to start every
/// check, plus the 6.5 seconds that the last check lasts. At 10,000 pings a
/// second, 10,000 links take about 17 seconds.
///
/// The checks are started evenly over that time instead of all at once, so the
/// network sees a steady stream rather than bursts that routers, firewalls and
/// the server's own receive buffer would drop. Lost answers would look like a
/// loss on the links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PingRate(u32);

impl PingRate {
    /// The rate unless a setting says otherwise: about 7 Mbit/s in each direction.
    pub const STANDARD: u32 = 10_000;
    /// The highest rate allowed. Pings are told apart by a 16-bit number, and
    /// all numbers sent within the 2 seconds that an answer may take must differ.
    pub const MOST: u32 = 30_000;

    /// A rate of so many pings per second, between 10 and [`Self::MOST`].
    pub fn new(per_second: u32) -> Result<Self, PingRateError> {
        if (u32::from(PINGS_PER_CHECK)..=Self::MOST).contains(&per_second) {
            Ok(Self(per_second))
        } else {
            Err(PingRateError)
        }
    }

    /// Pings per second.
    pub fn per_second(self) -> u32 {
        self.0
    }

    /// Time between the start of one check and the next.
    pub fn gap_between_checks(self) -> Duration {
        Duration::from_secs(u64::from(PINGS_PER_CHECK)) / self.0
    }

    /// When the check with this number starts, counted from the start of the
    /// round.
    pub fn start_of_check(self, number: usize) -> Duration {
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        self.gap_between_checks().saturating_mul(number)
    }
}

impl Default for PingRate {
    fn default() -> Self {
        Self(Self::STANDARD)
    }
}

/// A rate outside what is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("write a whole number of pings per second from 10 to 30000")]
pub struct PingRateError;

impl FromStr for PingRate {
    type Err = PingRateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text.trim().parse().map_err(|_| PingRateError)?)
    }
}

impl fmt::Display for PingRate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} pings per second", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_start_evenly() {
        let rate = PingRate::new(10_000).unwrap();
        assert_eq!(rate.gap_between_checks(), Duration::from_millis(1));
        assert_eq!(rate.start_of_check(0), Duration::ZERO);
        assert_eq!(rate.start_of_check(9_999), Duration::from_millis(9_999));

        let slow = PingRate::new(10).unwrap();
        assert_eq!(slow.start_of_check(3), Duration::from_secs(3));
    }

    #[test]
    fn only_rates_that_keep_pings_apart_are_allowed() {
        assert!(PingRate::new(9).is_err());
        assert!(PingRate::new(PingRate::MOST + 1).is_err());
        assert_eq!("30000".parse(), PingRate::new(30_000));
        assert!("fast".parse::<PingRate>().is_err());
        // 30,000 pings in the 2 seconds an answer may take stay below 65,536.
        assert!(PingRate::MOST * 2 < u32::from(u16::MAX));
    }
}
