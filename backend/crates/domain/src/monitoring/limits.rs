//! What is still fine for a link.

use serde::Serialize;
use utoipa::ToSchema;

use super::{CheckResult, Measurement};
use crate::{
    alerts::{AlertConditions, AlertEvent, AlertRule, AlertTarget, closest_rule},
    fields::Details,
};

/// Failed or bad checks in a row that it takes if no rule says otherwise.
const STANDARD_CHECKS: u32 = 3;

/// When a link counts as weak or down.
///
/// They come from the alert rules, also from those that are switched off, so
/// that the status on screen and the alerts never disagree.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
pub struct Limits {
    /// Failed checks in a row until a link is down.
    pub down_after: u32,
    /// Bad checks in a row until a link is weak, and good ones until it is not.
    pub weak_after: u32,
    /// Slowest average answer that is still fine.
    pub latency_ms: Option<f32>,
    /// Loss from which a check is bad, in percent.
    pub loss_percent: Option<f32>,
}

impl Limits {
    /// Finds the limits of a link: those of its closest rules. Where the rule
    /// for weak links leaves one open, what the ISP promised for this link counts.
    pub fn of_link(rules: &[AlertRule], target: AlertTarget, details: &Details) -> Self {
        let conditions = |event| {
            closest_rule(rules, event, target)
                .map_or_else(AlertConditions::default, |it| it.rule.conditions.clone())
        };
        let weak = conditions(AlertEvent::LinkWeak);
        let limit = |rule: Option<u32>, promised: &str| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_precision_loss,
                reason = "limits are small numbers"
            )]
            rule.map(|value| value as f32)
                .or_else(|| details.number(promised).map(|value| value as f32))
        };
        Self {
            down_after: conditions(AlertEvent::LinkDown)
                .checks
                .unwrap_or(STANDARD_CHECKS),
            weak_after: weak.checks.unwrap_or(STANDARD_CHECKS),
            latency_ms: limit(weak.latency_ms, "latency_limit_ms"),
            loss_percent: limit(weak.loss_percent, "loss_limit_percent"),
        }
    }

    /// Judges one check.
    pub fn judge(&self, check: &Measurement) -> CheckResult {
        if check.is_failed() {
            return CheckResult::Failed;
        }
        let is_slow = self
            .latency_ms
            .zip(check.avg_ms)
            .is_some_and(|(limit, latency)| latency > limit);
        // A limit of 0 would otherwise make every check bad.
        let is_lossy = check.loss_percent > 0.0
            && self
                .loss_percent
                .is_some_and(|limit| check.loss_percent >= limit);
        if is_slow || is_lossy {
            CheckResult::Bad
        } else {
            CheckResult::Good
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    const NOWHERE: AlertTarget = AlertTarget {
        project_id: None,
        location_id: None,
        link_id: None,
    };

    #[test]
    fn the_promise_of_the_isp_fills_in_for_the_rule() {
        let details = Details::from_values(BTreeMap::from([(
            "latency_limit_ms".to_owned(),
            serde_json::json!(40),
        )]));
        let limits = Limits::of_link(&[], NOWHERE, &details);
        assert_eq!((limits.down_after, limits.weak_after), (3, 3));
        assert_eq!((limits.latency_ms, limits.loss_percent), (Some(40.0), None));
    }

    #[test]
    fn judges_latency_and_loss() {
        let limits = Limits {
            down_after: 3,
            weak_after: 3,
            latency_ms: Some(50.0),
            loss_percent: Some(50.0),
        };
        let judge = |pings: [Option<f32>; 2]| limits.judge(&Measurement::new(pings.to_vec()));
        assert_eq!(judge([Some(50.0), Some(50.0)]), CheckResult::Good);
        assert_eq!(judge([Some(50.0), Some(60.0)]), CheckResult::Bad);
        assert_eq!(judge([Some(10.0), None]), CheckResult::Bad);
        assert_eq!(judge([None, None]), CheckResult::Failed);
    }
}
