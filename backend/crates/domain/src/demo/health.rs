//! How a made-up link behaves, and the pings that follow from it.

use crate::monitoring::PINGS_PER_CHECK;

/// How a made-up link has done over the last day, so the live view and the NOC
/// wall show every status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// Fast and steady the whole time.
    Steady,
    /// Slower than its limit for the last two hours, so it is weak now.
    SlowNow,
    /// Stopped answering 40 minutes ago, so it is down now.
    DownNow,
    /// Was down for half an hour, six hours ago, and is fine again.
    OutageEarlier,
    /// Loses a ping now and then, so it turns weak at times.
    Lossy,
}

/// Milliseconds a made-up link takes to answer each ping of a check made
/// `minutes_ago`, and `None` for a lost ping.
///
/// The same inputs always give the same answer, so the history looks the same
/// on every computer. `seed` tells links apart. The latency limit of a made-up
/// link is 80 ms.
pub fn demo_round_trips(health: Health, seed: u32, minutes_ago: u32) -> Vec<Option<f32>> {
    let is_down = match health {
        Health::DownNow => minutes_ago < 40,
        Health::OutageEarlier => (330..360).contains(&minutes_ago),
        _ => false,
    };
    (0..u32::from(PINGS_PER_CHECK))
        .map(|ping| {
            let noise = scatter(seed, minutes_ago, ping);
            if is_down || (health == Health::Lossy && noise % 100 < 2) {
                return None;
            }
            let base = 8 + seed % 25;
            let slow = if health == Health::SlowNow && minutes_ago < 120 {
                110
            } else {
                0
            };
            #[expect(clippy::cast_precision_loss, reason = "small numbers")]
            Some((base + slow + noise % 9) as f32)
        })
        .collect()
}

/// A number that looks random but follows from its inputs alone.
fn scatter(seed: u32, minutes_ago: u32, ping: u32) -> u32 {
    let mut value = seed
        .wrapping_mul(2_654_435_761)
        .wrapping_add(minutes_ago.wrapping_mul(40_503))
        .wrapping_add(ping.wrapping_mul(9_973));
    value ^= value >> 13;
    value = value.wrapping_mul(1_274_126_177);
    value ^ (value >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitoring::Measurement;

    fn check(health: Health, minutes_ago: u32) -> Measurement {
        Measurement::new(demo_round_trips(health, 7, minutes_ago))
    }

    #[test]
    fn sends_a_full_check() {
        assert_eq!(
            demo_round_trips(Health::Steady, 1, 0).len(),
            usize::from(PINGS_PER_CHECK)
        );
    }

    #[test]
    fn a_steady_link_always_answers_within_its_limit() {
        for minutes_ago in 0..1440 {
            let check = check(Health::Steady, minutes_ago);
            assert!(!check.is_failed());
            assert!(check.avg_ms.unwrap() < 80.0);
        }
    }

    #[test]
    fn a_link_that_is_down_now_answered_before() {
        assert!(check(Health::DownNow, 0).is_failed());
        assert!(check(Health::DownNow, 39).is_failed());
        assert!(!check(Health::DownNow, 40).is_failed());
    }

    #[test]
    fn a_slow_link_is_over_its_limit_only_lately() {
        assert!(check(Health::SlowNow, 0).avg_ms.unwrap() > 80.0);
        assert!(check(Health::SlowNow, 200).avg_ms.unwrap() < 80.0);
    }

    #[test]
    fn an_earlier_outage_is_over() {
        assert!(check(Health::OutageEarlier, 340).is_failed());
        assert!(!check(Health::OutageEarlier, 0).is_failed());
    }

    #[test]
    fn the_same_inputs_give_the_same_pings() {
        assert_eq!(
            demo_round_trips(Health::Lossy, 3, 90),
            demo_round_trips(Health::Lossy, 3, 90)
        );
    }
}
