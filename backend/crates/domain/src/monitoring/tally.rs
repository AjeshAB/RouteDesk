//! Adding up checks.

/// Sums over some checks, from which averages follow. Two of them can be added
/// without losing precision, which averages cannot.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tally {
    /// Checks made.
    pub checks: i64,
    /// Checks in which no ping was answered.
    pub failed_checks: i64,
    /// Pings sent.
    pub sent: i64,
    /// Pings answered.
    pub received: i64,
    /// Milliseconds of all answers together.
    pub latency_sum_ms: f64,
    /// Fastest answer.
    pub min_ms: Option<f32>,
    /// Slowest answer.
    pub max_ms: Option<f32>,
    /// Jitter of all checks together.
    pub jitter_sum_ms: f64,
    /// Checks that have a jitter.
    pub jitter_checks: i64,
}

impl Tally {
    /// Both together.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        let pick = |a: Option<f32>, b: Option<f32>, choose: fn(f32, f32) -> f32| match (a, b) {
            (Some(a), Some(b)) => Some(choose(a, b)),
            (a, b) => a.or(b),
        };
        Self {
            checks: self.checks + other.checks,
            failed_checks: self.failed_checks + other.failed_checks,
            sent: self.sent + other.sent,
            received: self.received + other.received,
            latency_sum_ms: self.latency_sum_ms + other.latency_sum_ms,
            min_ms: pick(self.min_ms, other.min_ms, f32::min),
            max_ms: pick(self.max_ms, other.max_ms, f32::max),
            jitter_sum_ms: self.jitter_sum_ms + other.jitter_sum_ms,
            jitter_checks: self.jitter_checks + other.jitter_checks,
        }
    }

    /// What is left without `other`, which must be a part of this. The fastest and
    /// slowest answer stay, because nobody knows which part they came from.
    #[must_use]
    pub fn without(self, other: Self) -> Self {
        Self {
            checks: self.checks - other.checks,
            failed_checks: self.failed_checks - other.failed_checks,
            sent: self.sent - other.sent,
            received: self.received - other.received,
            latency_sum_ms: self.latency_sum_ms - other.latency_sum_ms,
            jitter_sum_ms: self.jitter_sum_ms - other.jitter_sum_ms,
            jitter_checks: self.jitter_checks - other.jitter_checks,
            ..self
        }
    }

    /// Average latency.
    pub fn avg_ms(&self) -> Option<f64> {
        ratio(self.latency_sum_ms, self.received)
    }

    /// Average jitter.
    pub fn jitter_ms(&self) -> Option<f64> {
        ratio(self.jitter_sum_ms, self.jitter_checks)
    }

    /// Share of lost pings, in percent.
    pub fn loss_percent(&self) -> Option<f64> {
        #[expect(clippy::cast_precision_loss, reason = "far below 2^52 pings")]
        ratio((self.sent - self.received) as f64 * 100.0, self.sent)
    }
}

/// Divides, unless there is nothing to divide by.
fn ratio(sum: f64, count: i64) -> Option<f64> {
    #[expect(clippy::cast_precision_loss, reason = "far below 2^52 checks")]
    (count > 0).then_some(sum / count as f64)
}
