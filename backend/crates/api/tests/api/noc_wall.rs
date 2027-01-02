//! The NOC wall: down and weak links of every project, and its saved filters.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_location, add_project, id_of, link_details};

/// A link that works already, with the given role.
async fn add_link(client: &mut TestClient, location: Uuid, role: &str) -> Uuid {
    let link = link_details(client, role).await;
    let body = json!({ "location_id": location, "is_installed": true, "link": link });
    id_of(&client.post("/api/links", body).await.expect(201))
}

/// Sets the status of a link as monitoring would.
async fn set_status(app: &TestApp, link: Uuid, status: &str, minutes_ago: i32) {
    sqlx::query(
        "INSERT INTO link_monitors (link_id, address, status, status_since)
         VALUES ($1, '192.0.2.1', $2, now() - make_interval(mins => $3))
         ON CONFLICT (link_id) DO UPDATE
         SET status = EXCLUDED.status, status_since = EXCLUDED.status_since",
    )
    .bind(link)
    .bind(status)
    .bind(minutes_ago)
    .execute(&app.pool)
    .await
    .unwrap();
}

/// The links on a wall, by their ids.
fn ids(wall: &Value) -> Vec<Uuid> {
    wall["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["link"]["link_id"].as_str().unwrap().parse().unwrap())
        .collect()
}

/// Acme in Kochi runs on its backup, and Beta in Pune is cut off.
struct Network {
    acme_down: Uuid,
    acme_weak: Uuid,
    beta: Uuid,
    beta_down: Uuid,
}

async fn network(app: &TestApp, admin: &mut TestClient) -> Network {
    let acme = add_project(admin, "Acme").await;
    let kochi = add_location(admin, acme, "Kochi").await;
    let acme_down = add_link(admin, kochi, "Primary").await;
    let acme_weak = add_link(admin, kochi, "Secondary").await;
    let beta = add_project(admin, "Beta").await;
    let pune = add_location(admin, beta, "Pune").await;
    let beta_down = add_link(admin, pune, "Primary").await;
    let beta_up = add_link(admin, pune, "Secondary").await;
    let thane = add_location(admin, beta, "Thane").await;
    let beta_up_elsewhere = add_link(admin, thane, "Primary").await;
    set_status(app, acme_down, "down", 30).await;
    set_status(app, acme_weak, "weak", 5).await;
    set_status(app, beta_down, "down", 10).await;
    // The second link of Pune is switched off, so it does not save the site.
    set_status(app, beta_up, "up", 60).await;
    sqlx::query("UPDATE link_monitors SET is_on = FALSE WHERE link_id = $1")
        .bind(beta_up)
        .execute(&app.pool)
        .await
        .unwrap();
    set_status(app, beta_up_elsewhere, "up", 60).await;
    Network {
        acme_down,
        acme_weak,
        beta,
        beta_down,
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_wall_shows_problems_of_every_project_with_their_tickets(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let net = network(&app, &mut admin).await;
    // Monitoring raises a ticket for each link that has been down for a while.
    services::tickets::run_ticket_timer(&app.ctx).await.unwrap();

    let wall = admin.get("/api/noc-wall").await.expect(200);
    assert_eq!(
        (&wall["down"], &wall["weak"], &wall["up"]),
        (&json!(2), &json!(1), &json!(1))
    );
    assert_eq!(
        (&wall["locations_down"], &wall["locations_on_backup"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(wall["is_cut"], false);
    // Down before weak, and the longest outage first.
    assert_eq!(ids(&wall), [net.acme_down, net.beta_down, net.acme_weak]);
    let first = &wall["links"][0];
    assert_eq!(first["location_works"], true);
    assert_eq!(first["link"]["project_name"], "Acme");
    assert_eq!(
        first["link"]["ticket"]["subject"],
        "Link down: Jio at Kochi"
    );
    assert_eq!(wall["links"][1]["location_works"], false);
    assert!(wall["links"][2]["link"]["ticket"].is_null());

    let newest = admin.get("/api/noc-wall?sort=newest").await.expect(200);
    assert_eq!(ids(&newest), [net.beta_down, net.acme_down, net.acme_weak]);
    let weak = admin.get("/api/noc-wall?status=weak").await.expect(200);
    assert_eq!(ids(&weak), [net.acme_weak]);
    let beta = admin
        .get(&format!("/api/noc-wall?project_id={}", net.beta))
        .await
        .expect(200);
    assert_eq!(ids(&beta), [net.beta_down]);
    assert_eq!((&beta["down"], &beta["weak"]), (&json!(1), &json!(0)));

    // A closed ticket is not shown as the one to open.
    sqlx::query("UPDATE tickets SET resolved_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    let wall = admin.get("/api/noc-wall").await.expect(200);
    assert!(wall["links"][0]["link"]["ticket"].is_null());

    let choices = admin.get("/api/noc-wall/filter-choices").await.expect(200);
    assert_eq!(choices["projects"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_wall_needs_its_permission_and_is_never_for_customers(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let net = network(&app, &mut admin).await;
    services::tickets::run_ticket_timer(&app.ctx).await.unwrap();
    let paths = [
        "/api/noc-wall",
        "/api/noc-wall/filter-choices",
        "/api/noc-wall/filters",
    ];

    let mut monitor = app
        .signed_in_with("monitor@example.com", &["monitoring.view"])
        .await;
    for path in paths {
        monitor.get(path).await.expect(403);
    }
    let body = json!({ "name": "Mine", "is_shared": false, "settings": {} });
    monitor
        .post("/api/noc-wall/filters", body.clone())
        .await
        .expect(403);

    // Without the permission for tickets, the wall shows none.
    let mut wall_only = app
        .signed_in_with("wall@example.com", &["noc_wall.view"])
        .await;
    let wall = wall_only.get("/api/noc-wall").await.expect(200);
    assert_eq!(wall["links"].as_array().unwrap().len(), 3);
    assert!(wall["links"][0]["link"]["ticket"].is_null());

    let mut customer = app.customer_of("owner@example.com", &[net.beta]).await;
    for path in paths {
        customer.get(path).await.expect(403);
    }
    customer
        .post("/api/noc-wall/filters", body)
        .await
        .expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn saved_filters_are_private_until_a_lead_shares_one(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let net = network(&app, &mut admin).await;
    let mut member = app
        .signed_in_with("member@example.com", &["noc_wall.view"])
        .await;
    let mut other = app
        .signed_in_with("other@example.com", &["noc_wall.view"])
        .await;
    let mut lead = app
        .signed_in_with(
            "lead@example.com",
            &["noc_wall.view", "noc_wall.share_filters"],
        )
        .await;

    let mine = json!({
        "name": "  Beta down  ", "is_shared": false,
        "settings": { "project_id": net.beta, "status": "down", "search": " " },
    });
    let saved = member
        .post("/api/noc-wall/filters", mine.clone())
        .await
        .expect(201);
    assert_eq!(saved["name"], "Beta down");
    assert!(saved["settings"]["search"].is_null());
    assert!(saved["owner_name"].is_string());
    let path = format!("/api/noc-wall/filters/{}", id_of(&saved));
    let listed = member.get("/api/noc-wall/filters").await.expect(200);
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["settings"]["project_id"], json!(net.beta));

    // Nobody else knows about it.
    let theirs = other.get("/api/noc-wall/filters").await.expect(200);
    assert!(theirs.as_array().unwrap().is_empty());
    other.put(&path, mine.clone()).await.expect(404);
    other.delete(&path).await.expect(404);

    // Sharing needs the permission.
    let mut shared = mine.clone();
    shared["is_shared"] = json!(true);
    member.put(&path, shared.clone()).await.expect(403);
    member
        .post("/api/noc-wall/filters", shared.clone())
        .await
        .expect(403);
    let blank = json!({ "name": " ", "is_shared": false, "settings": {} });
    member
        .post("/api/noc-wall/filters", blank)
        .await
        .expect(422);

    let team = lead.post("/api/noc-wall/filters", shared).await.expect(201);
    let team_path = format!("/api/noc-wall/filters/{}", id_of(&team));
    let theirs = other.get("/api/noc-wall/filters").await.expect(200);
    assert_eq!(theirs.as_array().unwrap().len(), 1);
    other.put(&team_path, mine).await.expect(403);
    other.delete(&team_path).await.expect(403);

    let mut renamed = json!({ "name": "Beta", "is_shared": true, "settings": {} });
    let changed = lead.put(&team_path, renamed.clone()).await.expect(200);
    assert_eq!(changed["name"], "Beta");
    renamed["is_shared"] = json!(false);
    lead.put(&team_path, renamed).await.expect(200);
    assert!(
        other
            .get("/api/noc-wall/filters")
            .await
            .expect(200)
            .as_array()
            .unwrap()
            .is_empty()
    );

    member.delete(&path).await.expect(204);
    member.get("/api/noc-wall/filters").await.expect(200);
    let history = admin
        .get(&format!(
            "/api/history?entity_type=noc_wall_filter&entity_id={}",
            id_of(&saved)
        ))
        .await
        .expect(200);
    assert_eq!(history["total"], 2);
}
