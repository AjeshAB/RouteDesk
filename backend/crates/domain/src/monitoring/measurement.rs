//! The pings of one check.

use serde::Serialize;
use utoipa::ToSchema;

/// Every ping of one check, with what follows from them.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Measurement {
    /// Milliseconds until each ping was answered, in order. Empty for a lost one.
    pub round_trips: Vec<Option<f32>>,
    /// Pings sent.
    pub sent: u16,
    /// Pings answered.
    pub received: u16,
    /// Share of lost pings, in percent.
    pub loss_percent: f32,
    /// Fastest answer.
    pub min_ms: Option<f32>,
    /// Average time of the answers: the latency.
    pub avg_ms: Option<f32>,
    /// Slowest answer.
    pub max_ms: Option<f32>,
    /// Average difference between one answer and the next.
    pub jitter_ms: Option<f32>,
}

impl Measurement {
    /// Works out the figures of a check.
    pub fn new(round_trips: Vec<Option<f32>>) -> Self {
        let answers: Vec<f32> = round_trips.iter().copied().flatten().collect();
        let steps: Vec<f32> = answers
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .collect();
        let count = |length: usize| u16::try_from(length).unwrap_or(u16::MAX);
        let (sent, received) = (count(round_trips.len()), count(answers.len()));
        Self {
            sent,
            received,
            loss_percent: if sent == 0 {
                0.0
            } else {
                f32::from(sent - received) * 100.0 / f32::from(sent)
            },
            min_ms: answers.iter().copied().reduce(f32::min),
            avg_ms: average(&answers),
            max_ms: answers.iter().copied().reduce(f32::max),
            jitter_ms: average(&steps),
            round_trips,
        }
    }

    /// Whether no ping was answered.
    pub fn is_failed(&self) -> bool {
        self.received == 0
    }
}

/// The average, or `None` for no values.
fn average(values: &[f32]) -> Option<f32> {
    let count = u16::try_from(values.len())
        .ok()
        .filter(|count| *count > 0)?;
    Some(values.iter().sum::<f32>() / f32::from(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_out_loss_latency_and_jitter() {
        let check = Measurement::new(vec![Some(10.0), None, Some(14.0), Some(12.0)]);
        assert_eq!((check.sent, check.received), (4, 3));
        assert_eq!(check.loss_percent, 25.0);
        assert_eq!((check.min_ms, check.max_ms), (Some(10.0), Some(14.0)));
        assert_eq!(check.avg_ms, Some(12.0));
        assert_eq!(check.jitter_ms, Some(3.0));
    }

    #[test]
    fn a_check_without_answers_has_failed() {
        let check = Measurement::new(vec![None; 3]);
        assert!(check.is_failed());
        assert_eq!(check.loss_percent, 100.0);
        assert_eq!((check.avg_ms, check.jitter_ms), (None, None));
    }
}
