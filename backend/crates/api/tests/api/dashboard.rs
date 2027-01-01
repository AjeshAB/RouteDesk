//! The dashboard of customers: sites, rankings, outlook, and who may see them.

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_link, add_location, add_project, id_of, link_details,
};

const LIVE: &str = "/api/dashboard";
const PERFORMANCE: &str = "/api/dashboard/performance";

/// A live Jio link with a static IP address.
async fn add_live_link(client: &mut TestClient, location: Uuid, role: &str, address: &str) -> Uuid {
    let mut link = link_details(client, role).await;
    link["details"] = json!({ "static_ipv4": address });
    link["download_mbps"] = json!(100);
    let body = json!({ "location_id": location, "is_installed": true, "link": link });
    id_of(&client.post("/api/links", body).await.expect(201))
}

async fn run(app: &TestApp, sql: &'static str, link: Uuid, from: DateTime<Utc>, to: DateTime<Utc>) {
    sqlx::query(sql)
        .bind(link)
        .bind(from)
        .bind(to)
        .execute(&app.pool)
        .await
        .unwrap();
}

/// Pretends that a link was checked for 28 days and was down for the last
/// `down_hours` of them.
async fn add_past(app: &TestApp, link: Uuid, down_hours: i64) {
    let now = Utc::now();
    let (start, broke) = (
        now - TimeDelta::days(28),
        now - TimeDelta::hours(down_hours),
    );
    run(
        app,
        "INSERT INTO link_check_slots
         SELECT $1, slot, 30, 0, 300, 300, 3000, 10, 10, 0, 30
         FROM generate_series($2, $3, interval '30 minutes') AS slot",
        link,
        start,
        now,
    )
    .await;
    run(
        app,
        "INSERT INTO link_status_periods (link_id, status, started_at, ended_at)
         VALUES ($1, 'up', $2, $3)",
        link,
        start,
        broke,
    )
    .await;
    run(
        app,
        "INSERT INTO link_status_periods (link_id, status, started_at)
         SELECT $1, 'down', $2 WHERE $2 < $3",
        link,
        broke,
        now,
    )
    .await;
    run(
        app,
        "INSERT INTO link_monitors (link_id, status, status_since, last_checked_at, last_replied_at)
         SELECT $1, CASE WHEN $2 < $3 THEN 'down' ELSE 'up' END, $2, now(), $2",
        link,
        broke,
        now,
    )
    .await;
}

/// The names of the sites with their status.
fn statuses(dashboard: &Value) -> Vec<(&str, &str)> {
    let sites = dashboard["sites"].as_array().unwrap();
    sites
        .iter()
        .map(|site| {
            (
                site["name"].as_str().unwrap(),
                site["status"].as_str().unwrap(),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn shows_sites_rankings_and_outlook(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let acme = add_project(&mut admin, "Acme").await;
    let kochi = add_location(&mut admin, acme, "Kochi").await;
    let pune = add_location(&mut admin, acme, "Pune").await;
    let closed = add_location(&mut admin, acme, "Closed shop").await;
    let broken = add_live_link(&mut admin, kochi, "Primary", "203.0.113.10").await;
    let backup = add_live_link(&mut admin, kochi, "Secondary", "203.0.113.11").await;
    let lonely = add_live_link(&mut admin, pune, "Primary", "203.0.113.12").await;
    let gone = add_live_link(&mut admin, closed, "Primary", "203.0.113.13").await;
    add_link(&mut admin, pune, "Secondary").await;
    for (link, down_hours) in [(broken, 10), (backup, 0), (lonely, 5), (gone, 100)] {
        add_past(&app, link, down_hours).await;
    }
    sqlx::query("UPDATE locations SET status = 'closed' WHERE id = $1")
        .bind(closed)
        .execute(&app.pool)
        .await
        .unwrap();

    let mut owner = app.customer_of("owner@example.com", &[acme]).await;
    let live = owner.get(LIVE).await.expect(200);
    // Kochi still runs on its backup.
    assert_eq!(statuses(&live), [("Kochi", "weak"), ("Pune", "down")]);
    let links = live["sites"][0]["links"].as_array().unwrap();
    assert_eq!(
        (&links[0]["status"], &links[1]["status"]),
        (&json!("down"), &json!("up"))
    );
    assert_eq!(links[0]["address"], "203.0.113.10");
    assert_eq!(links[0]["download_mbps"], 100);
    assert!(links[0]["last_replied_at"].is_string());
    let unfinished = &live["sites"][1]["links"][1];
    assert_eq!(unfinished["status"], "unmonitored");

    let past = owner.get(PERFORMANCE).await.expect(200);
    assert_eq!(past["links"].as_array().unwrap().len(), 3);
    assert_eq!(past["link_ranking"]["best"], json!([backup, lonely]));
    assert_eq!(past["link_ranking"]["worst"], json!([broken]));
    // Both lost 10 of 1,344 hours, or 5 of 672. The same, but only one is best.
    assert_eq!(past["site_ranking"]["best"].as_array().unwrap().len(), 1);
    let insights: Vec<_> = past["insights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|insight| (insight["link_id"].clone(), insight["outlook"].clone()))
        .collect();
    assert_eq!(
        insights,
        [
            (json!(broken), json!("at_risk")),
            (json!(lonely), json!("at_risk")),
            (json!(backup), json!("steady")),
        ]
    );
    let expected = past["insights"][0]["expected_down_seconds"]
        .as_i64()
        .unwrap();
    assert!((expected - 10 * 3600).abs() < 60, "{expected}");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_see_only_their_own_and_staff_have_other_pages(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let acme = add_project(&mut admin, "Acme").await;
    let beta = add_project(&mut admin, "Beta").await;
    let kochi = add_location(&mut admin, acme, "Kochi").await;
    add_location(&mut admin, beta, "Pune").await;
    let link = add_live_link(&mut admin, kochi, "Primary", "203.0.113.10").await;
    add_past(&app, link, 10).await;

    let mut other = app.customer_of("other@example.com", &[beta]).await;
    let live = other.get(LIVE).await.expect(200);
    assert_eq!(statuses(&live), [("Pune", "unmonitored")]);
    assert_eq!(live["summary"]["down"], 0);
    let past = other.get(PERFORMANCE).await.expect(200);
    assert_eq!(
        (&past["links"], &past["insights"]),
        (&json!([]), &json!([]))
    );

    for path in [LIVE, PERFORMANCE] {
        app.visitor().get(path).await.expect(401);
        admin.get(path).await.expect(403);
    }
    // Each part of the dashboard needs its own permission.
    for permission in [
        "dashboard.view",
        "locations.view",
        "links.view",
        "monitoring.view",
    ] {
        sqlx::query(
            "DELETE FROM role_permissions USING roles
             WHERE roles.id = role_id AND roles.name = 'Customer' AND permission = $1",
        )
        .bind(permission)
        .execute(&app.pool)
        .await
        .unwrap();
        for path in [LIVE, PERFORMANCE] {
            other.get(path).await.expect(403);
        }
        sqlx::query(
            "INSERT INTO role_permissions (role_id, permission)
             SELECT id, $1 FROM roles WHERE name = 'Customer'",
        )
        .bind(permission)
        .execute(&app.pool)
        .await
        .unwrap();
    }
    other.get(LIVE).await.expect(200);
}
