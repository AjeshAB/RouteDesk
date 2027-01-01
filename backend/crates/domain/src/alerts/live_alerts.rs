//! Turning the status of links into alerts.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{AlertEvent, AlertRule, AlertRuleInput, AlertTarget, LiveLink, NewAlert, closest_rule};
use crate::monitoring::LinkStatus;

/// Hours for which "works again" counts as news.
const LINK_UP_HOURS: i64 = 24;

/// Lists the alerts that are true now.
///
/// The key of each names the outage it is about, so that the same outage is
/// reported once and the next one again.
pub fn live_alerts(links: &[LiveLink], rules: &[AlertRule], now: DateTime<Utc>) -> Vec<NewAlert> {
    let finder = Finder { rules, now };
    let mut alerts: Vec<NewAlert> = links
        .iter()
        .flat_map(|link| {
            [
                finder.link_down(link),
                finder.link_up(link),
                finder.link_weak(link),
                finder.link_unstable(link),
            ]
        })
        .flatten()
        .collect();

    let mut locations: BTreeMap<Uuid, Vec<&LiveLink>> = BTreeMap::new();
    for link in links {
        if let Some(id) = link.target.location_id {
            locations.entry(id).or_default().push(link);
        }
    }
    for (id, links) in &locations {
        alerts.extend(finder.site_down(*id, links));
        alerts.extend(finder.on_backup(*id, links));
    }
    alerts
}

/// Looks at links with the rules and the time at hand.
struct Finder<'a> {
    rules: &'a [AlertRule],
    now: DateTime<Utc>,
}

impl Finder<'_> {
    /// The rule for an event, unless it is switched off.
    fn rule(&self, event: AlertEvent, target: AlertTarget) -> Option<&AlertRuleInput> {
        closest_rule(self.rules, event, target)
            .map(|rule| &rule.rule)
            .filter(|rule| rule.is_on)
    }

    fn link_down(&self, link: &LiveLink) -> Option<NewAlert> {
        let event = AlertEvent::LinkDown;
        let rule = self.rule(event, link.target)?;
        let key = format!(
            "down:{}",
            outage_key(link.target.link_id, link.status_since)
        );
        link.is_down()
            .then(|| write(event, rule, link, link.target, key, link.status_since, ""))
    }

    fn link_up(&self, link: &LiveLink) -> Option<NewAlert> {
        let event = AlertEvent::LinkUp;
        let rule = self.rule(event, link.target)?;
        let (began, ended) = *link.outages.last()?;
        let ended = ended?;
        let is_news = !link.is_down() && self.now - ended < TimeDelta::hours(LINK_UP_HOURS);
        let key = format!("up:{}", outage_key(link.target.link_id, began));
        let lasted = describe_length(ended - began);
        is_news.then(|| write(event, rule, link, link.target, key, ended, &lasted))
    }

    fn link_weak(&self, link: &LiveLink) -> Option<NewAlert> {
        let event = AlertEvent::LinkWeak;
        let rule = self.rule(event, link.target)?;
        let key = format!(
            "weak:{}",
            outage_key(link.target.link_id, link.status_since)
        );
        let latest = match link.latest {
            Some((Some(latency), loss)) => format!("{latency:.0} ms, {loss:.0}% lost"),
            _ => "no answer to the latest check".to_owned(),
        };
        (link.status == LinkStatus::Weak).then(|| {
            write(
                event,
                rule,
                link,
                link.target,
                key,
                link.status_since,
                &latest,
            )
        })
    }

    fn link_unstable(&self, link: &LiveLink) -> Option<NewAlert> {
        let event = AlertEvent::LinkUnstable;
        let rule = self.rule(event, link.target)?;
        let (drops, minutes) = (rule.conditions.drops?, rule.conditions.minutes?);
        let start = self.now - TimeDelta::minutes(minutes.into());
        let recent: Vec<_> = link
            .outages
            .iter()
            .map(|(began, _)| *began)
            .filter(|began| *began >= start)
            .collect();
        let latest = *recent.last()?;
        let is_unstable = u32::try_from(recent.len()).unwrap_or(u32::MAX) >= drops;
        // One message a day is enough for a link that drops all day long.
        let day = link.local_time(self.now);
        let day = day.split(',').next().unwrap_or_default();
        let key = format!("unstable:{}:{day}", link.target.link_id.unwrap_or_default());
        let what = format!("{} times in {minutes} minutes", recent.len());
        is_unstable.then(|| write(event, rule, link, link.target, key, latest, &what))
    }

    fn site_down(&self, location_id: Uuid, links: &[&LiveLink]) -> Option<NewAlert> {
        let event = AlertEvent::SiteDown;
        // The location went down with the last of its links.
        let last = links.iter().max_by_key(|link| link.status_since)?;
        let target = location_of(last);
        let rule = self.rule(event, target)?;
        let is_down = links.iter().all(|link| link.is_down())
            && last.has_lasted(rule.conditions.minutes, self.now);
        let since = last.status_since;
        let key = format!("site_down:{}", outage_key(Some(location_id), since));
        is_down.then(|| write(event, rule, last, target, key, since, ""))
    }

    fn on_backup(&self, location_id: Uuid, links: &[&LiveLink]) -> Option<NewAlert> {
        let event = AlertEvent::OnBackup;
        let primary = links
            .iter()
            .find(|link| link.is_primary && link.is_down())?;
        let backup = links.iter().find(|link| !link.is_down())?;
        let target = location_of(primary);
        let rule = self.rule(event, target)?;
        let since = primary.status_since;
        let key = format!("on_backup:{}", outage_key(Some(location_id), since));
        primary
            .has_lasted(rule.conditions.minutes, self.now)
            .then(|| write(event, rule, backup, target, key, since, ""))
    }
}

/// The location of a link, without the link.
fn location_of(link: &LiveLink) -> AlertTarget {
    AlertTarget {
        link_id: None,
        ..link.target
    }
}

/// Names an outage by its record and its beginning.
fn outage_key(id: Option<Uuid>, began: DateTime<Utc>) -> String {
    format!("{}:{}", id.unwrap_or_default(), began.timestamp())
}

/// Writes an alert with the names of a link.
fn write(
    event: AlertEvent,
    rule: &AlertRuleInput,
    link: &LiveLink,
    target: AlertTarget,
    key: String,
    at: DateTime<Utc>,
    what: &str,
) -> NewAlert {
    let (subject, message) = rule.wording(event, |name| match name {
        "what" => what.to_owned(),
        "date" => link.local_time(at),
        _ => link.words.get(name),
    });
    NewAlert {
        event,
        target,
        invoice_id: None,
        ticket_id: None,
        user_ids: Vec::new(),
        time_zone: link.time_zone.clone(),
        key,
        subject,
        message,
    }
}

/// Writes a length of time: "3 h 5 min".
fn describe_length(length: TimeDelta) -> String {
    let minutes = length.num_minutes().max(1);
    match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, minutes) => format!("{minutes} min"),
        (0, hours, minutes) => format!("{hours} h {minutes} min"),
        (days, hours, _) => format!("{days} d {hours} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::{AlertConditions, AlertOwner, AlertRecipients, AlertWords};

    fn now() -> DateTime<Utc> {
        "2027-01-01T12:00:00Z".parse().unwrap()
    }

    fn ago(minutes: i64) -> DateTime<Utc> {
        now() - TimeDelta::minutes(minutes)
    }

    fn rules() -> Vec<AlertRule> {
        let conditions = AlertConditions {
            drops: Some(3),
            ..AlertConditions::default()
        };
        AlertEvent::ALL
            .into_iter()
            .map(|event| AlertRule {
                id: Uuid::nil(),
                event,
                owner: AlertOwner::COMPANY,
                rule: AlertRuleInput {
                    is_on: true,
                    conditions: AlertConditions {
                        minutes: Some(if event == AlertEvent::LinkUnstable {
                            60
                        } else {
                            5
                        }),
                        ..conditions.clone()
                    },
                    recipients: AlertRecipients::default(),
                    on_screen: true,
                    by_email: false,
                    window: None,
                    repeat_minutes: None,
                    escalation: None,
                    subject: None,
                    message: None,
                },
            })
            .collect()
    }

    /// A link at the same location as all others here.
    fn link(number: u128, status: LinkStatus, minutes: i64) -> LiveLink {
        LiveLink {
            target: AlertTarget {
                project_id: Some(Uuid::from_u128(100)),
                location_id: Some(Uuid::from_u128(200)),
                link_id: Some(Uuid::from_u128(number)),
            },
            words: AlertWords {
                location: "Kochi".to_owned(),
                isp: format!("ISP {number}"),
                ..AlertWords::default()
            },
            time_zone: "Asia/Kolkata".to_owned(),
            utc_offset_minutes: 330,
            is_primary: number == 1,
            status,
            status_since: ago(minutes),
            latest: Some((Some(120.4), 10.0)),
            outages: vec![],
        }
    }

    fn events(links: &[LiveLink]) -> Vec<AlertEvent> {
        let alerts = live_alerts(links, &rules(), now());
        alerts.into_iter().map(|alert| alert.event).collect()
    }

    #[test]
    fn a_location_runs_on_its_backup_until_that_is_down_too() {
        use AlertEvent::{LinkDown, OnBackup, SiteDown};
        let primary = link(1, LinkStatus::Down, 10);
        let on_backup = [primary.clone(), link(2, LinkStatus::Up, 500)];
        assert_eq!(events(&on_backup), [LinkDown, OnBackup]);

        // Both are down, but the second one not for 5 minutes yet.
        let just_now = [primary.clone(), link(2, LinkStatus::Down, 4)];
        assert_eq!(events(&just_now), [LinkDown, LinkDown]);
        let all_down = [primary, link(2, LinkStatus::Down, 5)];
        assert_eq!(events(&all_down), [LinkDown, LinkDown, SiteDown]);
    }

    #[test]
    fn messages_say_since_when_in_local_time() {
        let alerts = live_alerts(&[link(1, LinkStatus::Weak, 30)], &rules(), now());
        assert_eq!(alerts[0].subject, "Weak link: ISP 1 at Kochi");
        assert!(
            alerts[0].message.starts_with(
                "The link has been slow or losing packets since 1 Jan 2027, 5:00 PM: 120 ms, 10% lost."
            ),
            "{}",
            alerts[0].message
        );
    }

    #[test]
    fn a_link_that_works_again_is_news_for_a_day() {
        let mut up = link(2, LinkStatus::Up, 60);
        up.outages = vec![(ago(185), Some(ago(60)))];
        let alerts = live_alerts(std::slice::from_ref(&up), &rules(), now());
        assert_eq!(alerts[0].event, AlertEvent::LinkUp);
        assert!(alerts[0].message.contains("down for 2 h 5 min"));
        up.outages = vec![(ago(1600), Some(ago(1500)))];
        assert!(events(&[up]).is_empty());
    }

    #[test]
    fn a_link_that_keeps_dropping_is_reported() {
        let mut shaky = link(2, LinkStatus::Up, 1);
        let drops = |minutes: [i64; 3]| minutes.map(|it| (ago(it), Some(ago(it - 1)))).to_vec();
        shaky.outages = drops([61, 30, 2]);
        assert_eq!(events(std::slice::from_ref(&shaky)), [AlertEvent::LinkUp]);
        shaky.outages = drops([59, 30, 2]);
        assert_eq!(
            events(&[shaky]),
            [AlertEvent::LinkUp, AlertEvent::LinkUnstable]
        );
    }

    #[test]
    fn rules_that_are_off_stay_silent() {
        let mut rules = rules();
        for rule in &mut rules {
            rule.rule.is_on = false;
        }
        let links = [link(1, LinkStatus::Down, 10)];
        assert!(live_alerts(&links, &rules, now()).is_empty());
    }
}
