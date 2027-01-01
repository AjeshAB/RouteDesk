//! Finding the best and the worst.

use std::cmp::Ordering;

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::monitoring::LinkTotals;

/// How many are named on each side.
pub const RANKED: usize = 3;
/// What was monitored for less than a day says too little to be compared.
const SHORTEST_SECONDS: i64 = 24 * 60 * 60;

/// The ids of the best and the worst. Nothing is on both sides.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct Ranking {
    /// The best first.
    pub best: Vec<Uuid>,
    /// The worst first. Leaves out what had no trouble at all.
    pub worst: Vec<Uuid>,
}

impl Ranking {
    /// Compares by the time without trouble, then by lost pings and latency.
    pub fn new<'a>(items: impl IntoIterator<Item = (Uuid, Option<f64>, &'a LinkTotals)>) -> Self {
        let mut items: Vec<_> = items
            .into_iter()
            .filter(|(_, _, totals)| totals.monitored_seconds >= SHORTEST_SECONDS)
            .filter_map(|(id, quality, totals)| Some((id, quality?, totals)))
            .collect();
        items.sort_by(|(_, a_quality, a), (_, b_quality, b)| {
            b_quality
                .total_cmp(a_quality)
                .then(lower_first(a.loss_percent, b.loss_percent))
                .then(lower_first(a.avg_ms, b.avg_ms))
        });
        // With few items, the better half is best and the rest is worst.
        let best = items.len().div_ceil(2).min(RANKED);
        let (top, rest) = items.split_at(best);
        Self {
            best: top.iter().map(|(id, ..)| *id).collect(),
            worst: rest
                .iter()
                .rev()
                .filter(|(_, quality, _)| *quality < 100.0)
                .take(RANKED)
                .map(|(id, ..)| *id)
                .collect(),
        }
    }
}

/// Puts the lower figure first, and a missing one last.
fn lower_first(a: Option<f64>, b: Option<f64>) -> Ordering {
    a.unwrap_or(f64::MAX).total_cmp(&b.unwrap_or(f64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(monitored_seconds: i64, avg_ms: f64) -> LinkTotals {
        LinkTotals {
            monitored_seconds,
            avg_ms: Some(avg_ms),
            ..LinkTotals::default()
        }
    }

    fn rank(qualities: &[f64]) -> (Vec<u128>, Vec<u128>) {
        let month = totals(30 * SHORTEST_SECONDS, 10.0);
        let items = (0..).zip(qualities);
        let ranking =
            Ranking::new(items.map(|(id, quality)| (Uuid::from_u128(id), Some(*quality), &month)));
        let ids = |list: Vec<Uuid>| list.into_iter().map(|id| id.as_u128()).collect();
        (ids(ranking.best), ids(ranking.worst))
    }

    #[test]
    fn names_the_best_and_the_worst_once() {
        let qualities = [99.0, 70.0, 100.0, 95.0, 80.0, 98.0, 90.0];
        assert_eq!(rank(&qualities), (vec![2, 0, 5], vec![1, 4, 6]));
        assert_eq!(rank(&[90.0, 99.0, 95.0]), (vec![1, 2], vec![0]));
        assert_eq!(rank(&[90.0]), (vec![0], vec![]));
        assert_eq!(rank(&[]), (vec![], vec![]));
    }

    #[test]
    fn a_link_without_trouble_is_never_among_the_worst() {
        assert_eq!(rank(&[100.0; 6]).1, Vec::<u128>::new());
    }

    #[test]
    fn leaves_out_new_links_and_prefers_the_faster_one() {
        let (new, slow, fast) = (
            totals(60, 1.0),
            totals(SHORTEST_SECONDS, 50.0),
            totals(SHORTEST_SECONDS, 5.0),
        );
        let id = Uuid::from_u128;
        let items = [
            (id(1), Some(100.0), &new),
            (id(2), Some(99.0), &slow),
            (id(3), Some(99.0), &fast),
        ];
        let ranking = Ranking::new(items);
        assert_eq!((ranking.best, ranking.worst), (vec![id(3)], vec![id(2)]));
    }
}
