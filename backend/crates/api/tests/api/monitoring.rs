//! Monitoring: checks, statuses, figures, alerts, and who may see them.

use std::{net::IpAddr, sync::Arc};

use chrono::{DateTime, TimeDelta, Utc};
use domain::monitoring::PingRate;
use integrations::ping::Pinger;
use serde_json::{Value, json};
use services::monitoring::{Round, check_links};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_location, add_project, id_of, link_details};

const ADDRESS: &str = "203.0.113.10";
/// Stands for an address that answers as long as we are online.
const REFERENCE: &str = "192.0.2.1";

/// Good answers.
const GOOD: [Option<f32>; 2] = [Some(10.0), Some(14.0)];
/// No answers.
const NOTHING: [Option<f32>; 1] = [None];

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

/// A live Jio link with a static IP address.
async fn add_live_link(client: &mut TestClient, location: Uuid, role: &str, address: &str) -> Uuid {
    let mut link = link_details(client, role).await;
    link["details"] = json!({ "static_ipv4": format!("{address}/29") });
    let body = json!({ "location_id": location, "is_installed": true, "link": link });
    id_of(&client.post("/api/links", body).await.expect(201))
}

/// A project with one location and one live link.
async fn add_monitored_link(client: &mut TestClient) -> (Uuid, Uuid, Uuid) {
    let project = add_project(client, "Acme").await;
    let location = add_location(client, project, "Kochi").await;
    let link = add_live_link(client, location, "Primary", ADDRESS).await;
    (project, location, link)
}

/// Checks all links once.
async fn check(app: &TestApp, at: DateTime<Utc>) -> Round {
    let pinger: Arc<dyn Pinger> = app.pinger.clone();
    check_links(
        &app.pool,
        &pinger,
        &[ip(REFERENCE)],
        PingRate::default(),
        at,
    )
    .await
    .unwrap()
}

/// Checks all links once a minute while they answer like this. The last check is
/// made `until` minutes ago.
async fn check_often(app: &TestApp, answers: &[Option<f32>], checks: i64, until: i64) {
    app.pinger.answer(ip(ADDRESS), answers);
    for number in (0..checks).rev() {
        let at = Utc::now() - TimeDelta::minutes(until + number);
        assert_eq!(check(app, at).await, Round::Done(1));
    }
}

/// Subjects of the alerts that are true now.
async fn open_alerts(app: &TestApp, client: &mut TestClient) -> Vec<String> {
    services::alerts::run_alerts(&app.ctx).await.unwrap();
    let list = client.get("/api/alerts?only_open=true").await.expect(200);
    let mut subjects: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|alert| alert["subject"].as_str().unwrap().to_owned())
        .collect();
    subjects.sort();
    subjects
}

/// The only link in the live view.
async fn live(client: &mut TestClient) -> Value {
    client.get("/api/monitoring/links").await.expect(200)["items"][0].clone()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_outage_is_noticed_reported_and_counted(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, _, link) = add_monitored_link(&mut admin).await;
    app.pinger.answer(ip(REFERENCE), &GOOD);
    assert_eq!(live(&mut admin).await["status"], "waiting");

    check_often(&app, &GOOD, 4, 10).await;
    assert_eq!(live(&mut admin).await["status"], "up");
    check_often(&app, &NOTHING, 2, 8).await;
    assert_eq!(live(&mut admin).await["status"], "up");
    assert!(open_alerts(&app, &mut admin).await.is_empty());

    check_often(&app, &NOTHING, 3, 5).await;
    let down = live(&mut admin).await;
    assert_eq!(down["status"], "down");
    assert_eq!(down["address"], ADDRESS);
    assert_eq!(down["recent"].as_array().unwrap().len(), 9);
    assert!(down["recent"][8]["avg_ms"].is_null());
    let expected = ["Link down: Jio at Kochi", "Location down: Kochi"];
    assert_eq!(open_alerts(&app, &mut admin).await, expected);

    check_often(&app, &GOOD, 5, 0).await;
    assert_eq!(live(&mut admin).await["status"], "up");
    let expected = ["Link back up: Jio at Kochi"];
    assert_eq!(open_alerts(&app, &mut admin).await, expected);

    let path = format!("/api/links/{link}/analytics");
    for range in ["day", "week"] {
        let figures = admin
            .get(&format!("{path}?range={range}"))
            .await
            .expect(200);
        let totals = &figures["totals"];
        // Down from the first failed check to the first answer: 5 of 13 minutes.
        assert_eq!(totals["outages"], 1, "{range}");
        assert_eq!(totals["down_seconds"], 300, "{range}");
        let uptime = totals["uptime_percent"].as_f64().unwrap();
        assert!(
            (uptime - 8.0 * 100.0 / 13.0).abs() < 0.2,
            "{range}: {uptime}"
        );
        assert_eq!(
            (&totals["checks"], &totals["failed_checks"]),
            (&json!(14), &json!(5))
        );
        assert_eq!(
            (&totals["sent"], &totals["received"]),
            (&json!(140), &json!(90))
        );
        assert_eq!(totals["avg_ms"], 12.0);
        assert_eq!(totals["jitter_ms"], 4.0);
        assert_eq!(figures["p95_ms"], 12.0);
        let statuses: Vec<_> = figures["periods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|period| period["status"].as_str().unwrap())
            .collect();
        assert_eq!(statuses, ["up", "down", "up"]);
    }
    let year = admin.get(&format!("{path}?range=year")).await.expect(200);
    assert!(year["p95_ms"].is_null());

    let log = format!("/api/links/{link}/checks");
    let all = admin.get(&log).await.expect(200);
    assert_eq!(all["total"], 14);
    assert_eq!(all["items"][0]["round_trips"].as_array().unwrap().len(), 10);
    let losses = admin
        .get(&format!("{log}?only_losses=true"))
        .await
        .expect(200);
    assert_eq!(losses["total"], 5);

    let report = admin
        .get("/api/monitoring/report?range=week&sort=uptime")
        .await
        .expect(200);
    let row = &report["items"][0];
    assert_eq!(
        (&row["outages"], &row["down_seconds"]),
        (&json!(1), &json!(300))
    );
    assert_eq!(row["longest_outage_seconds"], 300);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_lossy_link_is_weak_and_a_location_can_run_on_its_backup(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, location, _) = add_monitored_link(&mut admin).await;
    add_live_link(&mut admin, location, "Secondary", "203.0.113.20").await;
    app.pinger.answer(ip(REFERENCE), &GOOD);
    // One of ten pings is lost. The starting rule allows less than 5%.
    let mut lossy = vec![Some(20.0); 9];
    lossy.push(None);
    app.pinger.answer(ip("203.0.113.20"), &lossy);
    for minute in (0..8).rev() {
        check(&app, Utc::now() - TimeDelta::minutes(minute)).await;
    }

    let summary = admin.get("/api/monitoring/summary").await.expect(200);
    assert_eq!((&summary["down"], &summary["weak"]), (&json!(1), &json!(1)));
    assert_eq!(summary["is_stopped"], false);
    let weak = admin
        .get("/api/monitoring/links?status=weak&search=113.20")
        .await
        .expect(200);
    assert_eq!(weak["total"], 1);
    let expected = [
        "Link down: Jio at Kochi",
        "On backup: Kochi",
        "Weak link: Jio at Kochi",
    ];
    assert_eq!(open_alerts(&app, &mut admin).await, expected);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn nothing_is_stored_while_we_are_offline_ourselves(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, _, link) = add_monitored_link(&mut admin).await;
    assert_eq!(check(&app, Utc::now()).await, Round::Offline);
    let log = admin
        .get(&format!("/api/links/{link}/checks"))
        .await
        .expect(200);
    assert_eq!(log["total"], 0);
    let summary = admin.get("/api/monitoring/summary").await.expect(200);
    assert_eq!(summary["is_stopped"], true);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_that_answers_shows_that_we_are_online(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, location, silent) = add_monitored_link(&mut admin).await;
    let answering = add_live_link(&mut admin, location, "Backup", "203.0.113.20").await;
    app.pinger.answer(ip("203.0.113.20"), &GOOD);
    // The reference address does not answer, but the other link does.
    assert_eq!(check(&app, Utc::now()).await, Round::Done(2));
    for (link, received) in [(silent, 0), (answering, 10)] {
        let log = admin
            .get(&format!("/api/links/{link}/checks"))
            .await
            .expect(200);
        assert_eq!(log["total"], 1);
        assert_eq!(log["items"][0]["received"], received);
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn time_without_checks_counts_for_nothing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, _, link) = add_monitored_link(&mut admin).await;
    check_often(&app, &GOOD, 3, 60).await;
    check_often(&app, &GOOD, 3, 0).await;
    let path = format!("/api/links/{link}/analytics?range=day");
    let figures = admin.get(&path).await.expect(200);
    assert_eq!(figures["totals"]["monitored_seconds"], 240);
    assert_eq!(figures["totals"]["uptime_percent"], 100.0);
    assert_eq!(figures["periods"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn monitoring_can_be_switched_off_and_pointed_elsewhere(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, _, link) = add_monitored_link(&mut admin).await;
    check_often(&app, &GOOD, 2, 0).await;
    let path = format!("/api/links/{link}/monitoring");

    for address in ["127.0.0.1", "nonsense", "203.0.113.0/24"] {
        let body = json!({ "is_on": true, "address": address });
        let error = admin.put(&path, body).await.expect(422);
        assert!(error["fields"]["address"].is_string(), "{address}");
    }
    let off = json!({ "is_on": false, "address": "198.51.100.7" });
    let after = admin.put(&path, off).await.expect(200);
    assert_eq!(after["address"], "198.51.100.7");
    assert!(after["status"].is_null());
    assert_eq!(live(&mut admin).await["status"], "unmonitored");
    assert_eq!(check(&app, Utc::now()).await, Round::Done(0));
    let history = admin
        .get(&format!("/api/history?entity_type=link&entity_id={link}"))
        .await
        .expect(200);
    let changes = &history["items"][0]["changes"];
    assert_eq!(changes["Monitoring: is_on"]["to"], false);

    // A link that is not live any more is left alone as well.
    let on = json!({ "is_on": true, "address": null });
    admin.put(&path, on).await.expect(200);
    check_often(&app, &GOOD, 1, 0).await;
    sqlx::query("UPDATE links SET stage = 'blocked'")
        .execute(&app.pool)
        .await
        .unwrap();
    assert_eq!(check(&app, Utc::now()).await, Round::Done(0));
    let running: i64 =
        sqlx::query_scalar("SELECT count(*) FROM link_status_periods WHERE ended_at IS NULL")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(running, 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_can_be_pinged_at_once_without_a_trace(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, location, link) = add_monitored_link(&mut admin).await;
    app.pinger.answer(ip(ADDRESS), &GOOD);
    let result = admin
        .post(&format!("/api/links/{link}/ping"), Value::Null)
        .await
        .expect(200);
    assert_eq!(
        (&result["sent"], &result["received"]),
        (&json!(10), &json!(10))
    );
    assert_eq!(live(&mut admin).await["status"], "waiting");

    let without_address = crate::support::add_link(&mut admin, location, "Backup").await;
    admin
        .post(&format!("/api/links/{without_address}/ping"), Value::Null)
        .await
        .expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_action_needs_its_permission_and_customers_see_only_their_links(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (project, _, link) = add_monitored_link(&mut admin).await;
    let other = add_project(&mut admin, "Beta").await;
    check_often(&app, &GOOD, 1, 0).await;
    let reads = [
        "/api/monitoring/links".to_owned(),
        "/api/monitoring/summary".to_owned(),
        "/api/monitoring/report?range=day&sort=loss".to_owned(),
        "/api/monitoring/groups?by=project&range=day&sort=loss".to_owned(),
        "/api/monitoring/filters".to_owned(),
        format!("/api/links/{link}/monitoring"),
        format!("/api/links/{link}/analytics?range=day"),
        format!("/api/links/{link}/checks"),
    ];
    let settings = json!({ "is_on": false, "address": null });
    let (monitoring, ping) = (
        format!("/api/links/{link}/monitoring"),
        format!("/api/links/{link}/ping"),
    );

    let mut nobody = app
        .signed_in_with("none@example.com", &["links.view"])
        .await;
    for path in &reads {
        nobody.get(path).await.expect(403);
    }
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["monitoring.view"])
        .await;
    for path in &reads {
        viewer.get(path).await.expect(200);
    }
    viewer.put(&monitoring, settings.clone()).await.expect(403);
    viewer.post(&ping, Value::Null).await.expect(403);

    let mut owner = app.customer_of("owner@example.com", &[project]).await;
    for path in &reads {
        owner.get(path).await.expect(200);
    }
    owner.put(&monitoring, settings).await.expect(403);
    owner.post(&ping, Value::Null).await.expect(403);

    let mut stranger = app.customer_of("stranger@example.com", &[other]).await;
    assert_eq!(stranger.get(&reads[0]).await.expect(200)["total"], 0);
    assert_eq!(stranger.get(&reads[1]).await.expect(200)["up"], 0);
    assert_eq!(stranger.get(&reads[2]).await.expect(200)["total"], 0);
    assert_eq!(stranger.get(&reads[3]).await.expect(200)["total"], 0);
    for path in &reads[5..] {
        stranger.get(path).await.expect(404);
    }
}

/// Names of the groups with their links down, weak, up and unmonitored.
async fn groups(client: &mut TestClient, query: &str) -> Vec<(String, [i64; 4])> {
    let path = format!("/api/monitoring/groups?range=day&{query}");
    let list = client.get(&path).await.expect(200);
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            let counts = ["down", "weak", "up", "unmonitored"];
            (
                group["name"].as_str().unwrap().to_owned(),
                counts.map(|status| group[status].as_i64().unwrap()),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn links_can_be_filtered_sorted_and_added_up_by_project(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (acme, kochi, _) = add_monitored_link(&mut admin).await;
    add_live_link(&mut admin, kochi, "Secondary", "203.0.113.20").await;
    let beta = add_project(&mut admin, "Beta").await;
    let calicut = add_location(&mut admin, beta, "Calicut").await;
    add_live_link(&mut admin, calicut, "Primary", "203.0.113.30").await;
    crate::support::add_link(&mut admin, calicut, "Backup").await;
    sqlx::query("UPDATE locations SET region_code = 'KL' WHERE id = $1")
        .bind(calicut)
        .execute(&app.pool)
        .await
        .unwrap();
    app.pinger.answer(ip(REFERENCE), &GOOD);
    app.pinger.answer(ip(ADDRESS), &[Some(30.0)]);
    app.pinger.answer(ip("203.0.113.20"), &[Some(10.0)]);
    for minute in (0..5).rev() {
        check(&app, Utc::now() - TimeDelta::minutes(minute)).await;
    }

    let all = [
        ("Beta".to_owned(), [1, 0, 0, 1]),
        ("Acme".to_owned(), [0, 0, 2, 0]),
    ];
    assert_eq!(groups(&mut admin, "by=project&sort=problems").await, all);
    let mut by_name = all.clone();
    by_name.reverse();
    assert_eq!(groups(&mut admin, "by=project&sort=name").await, by_name);
    // A status picks the groups, but they still count all of their links.
    assert_eq!(
        groups(&mut admin, "by=project&sort=name&status=down").await,
        all[..1]
    );
    assert_eq!(
        groups(&mut admin, "by=isp&sort=uptime").await,
        [("Jio".to_owned(), [1, 0, 2, 1])]
    );
    let places = admin
        .get("/api/monitoring/groups?range=day&by=location&sort=latency")
        .await
        .expect(200);
    assert_eq!(places["items"][0]["name"], "Kochi");
    assert_eq!(places["items"][0]["project_name"], "Acme");
    assert_eq!(places["items"][0]["avg_ms"], 20.0);
    assert_eq!(places["items"][0]["uptime_percent"], 100.0);
    assert_eq!(places["items"][1]["uptime_percent"], 0.0);

    let choices = admin.get("/api/monitoring/filters").await.expect(200);
    assert_eq!(choices["projects"].as_array().unwrap().len(), 2);
    assert_eq!(choices["locations"][0]["name"], "Calicut");
    assert_eq!(
        choices["regions"],
        json!([{ "value": "IN-KL", "label": "Kerala" }])
    );
    let role = choices["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|role| role["label"] == "Primary")
        .unwrap();
    let role = role["value"].as_str().unwrap();
    let isp = choices["isps"][0]["value"].as_str().unwrap();

    // The list, the counts and the report follow the same filters.
    for (filter, links, checked) in [
        (format!("project_id={acme}"), 2, 2),
        (format!("location_id={calicut}"), 2, 1),
        (format!("role_id={role}"), 2, 2),
        (format!("isp_id={isp}"), 4, 3),
        ("region=IN-KL".to_owned(), 2, 1),
        (format!("project_id={acme}&role_id={role}"), 1, 1),
        ("search=113.20".to_owned(), 1, 1),
    ] {
        let list = admin
            .get(&format!("/api/monitoring/links?{filter}"))
            .await
            .expect(200);
        assert_eq!(list["total"], links, "{filter}");
        let summary = admin
            .get(&format!("/api/monitoring/summary?{filter}"))
            .await
            .expect(200);
        let counted: i64 = ["down", "weak", "up", "waiting", "unmonitored"]
            .iter()
            .map(|status| summary[status].as_i64().unwrap())
            .sum();
        assert_eq!(counted, links, "{filter}");
        let report = admin
            .get(&format!(
                "/api/monitoring/report?range=day&sort=uptime&{filter}"
            ))
            .await
            .expect(200);
        assert_eq!(report["total"], checked, "{filter}");
    }
    for (sort, first) in [
        ("problems", "203.0.113.30"),
        ("latency", ADDRESS),
        ("loss", "203.0.113.30"),
        ("name", ADDRESS),
    ] {
        let list = admin
            .get(&format!("/api/monitoring/links?sort={sort}"))
            .await
            .expect(200);
        assert_eq!(list["items"][0]["address"], first, "{sort}");
    }

    // Customers only find out about their own projects, also by asking for others.
    let mut owner = app.customer_of("owner@example.com", &[acme]).await;
    assert_eq!(
        groups(&mut owner, "by=project&sort=name").await,
        by_name[..1]
    );
    assert!(
        groups(&mut owner, &format!("by=isp&sort=name&project_id={beta}"))
            .await
            .is_empty()
    );
    let own = owner.get("/api/monitoring/filters").await.expect(200);
    assert_eq!(own["projects"].as_array().unwrap().len(), 1);
    assert_eq!(own["locations"].as_array().unwrap().len(), 1);
    assert_eq!(own["regions"], json!([]));
}
