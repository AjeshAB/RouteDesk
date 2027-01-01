//! Tickets that monitoring raises for links that are down.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_live_link, add_location, add_project, id_of, status_change,
};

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

async fn run(app: &TestApp) {
    services::tickets::run_ticket_timer(&app.ctx).await.unwrap();
}

/// The tickets about a link, newest first.
async fn tickets(client: &mut TestClient, link: Uuid) -> Vec<Value> {
    let body = json!({ "query": {}, "place": { "link_id": link } });
    let found = client.post("/api/tickets/search", body).await.expect(200);
    found["items"].as_array().unwrap().clone()
}

/// The notes in a timeline that no rule wrote, oldest first.
async fn notes(client: &mut TestClient, ticket: &Value) -> Vec<String> {
    let path = format!("/api/tickets/{}/timeline", id_of(ticket));
    let timeline = client.get(&path).await.expect(200);
    let items = timeline["items"].as_array().unwrap();
    let bodies = items
        .iter()
        .rev()
        .filter(|it| it["rule_name"].is_null())
        .filter_map(|it| it["entry"]["body"].as_str());
    bodies.map(str::to_owned).collect()
}

async fn working_link(client: &mut TestClient) -> Uuid {
    let project = add_project(client, "Acme").await;
    let location = add_location(client, project, "Kochi").await;
    add_live_link(client, location).await
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_outage_gets_one_ticket(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let link = working_link(&mut admin).await;
    set_status(&app, link, "down", 3).await;
    run(&app).await;
    assert!(tickets(&mut admin, link).await.is_empty(), "too early");
    set_status(&app, link, "down", 6).await;
    run(&app).await;
    run(&app).await;
    let found = tickets(&mut admin, link).await;
    assert_eq!(found.len(), 1);
    let ticket = &found[0];
    assert_eq!(ticket["subject"], "Link down: Jio at Kochi");
    assert_eq!(ticket["team_name"], "Network Warriors");
    assert!(ticket["created_by_name"].is_null());

    set_status(&app, link, "up", 0).await;
    run(&app).await;
    run(&app).await;
    let told = notes(&mut admin, ticket).await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("Monitoring: the link works again since"));

    // While the ticket is open, the next outage belongs to it.
    set_status(&app, link, "down", 10).await;
    run(&app).await;
    assert_eq!(tickets(&mut admin, link).await.len(), 1);
    assert_eq!(notes(&mut admin, ticket).await.len(), 2);

    // Closing it during the outage does not bring the next one.
    let mut change = status_change(&mut admin, "Open", "Closed").await;
    change["details"] = json!({ "cause": "Fibre cut" });
    let path = format!("/api/tickets/{}/status", id_of(ticket));
    admin.post(&path, change).await.expect(200);
    run(&app).await;
    assert_eq!(tickets(&mut admin, link).await.len(), 1);
    sqlx::query("UPDATE tickets SET resolved_at = now() - interval '1 hour'")
        .execute(&app.pool)
        .await
        .unwrap();
    run(&app).await;
    assert_eq!(tickets(&mut admin, link).await.len(), 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn no_ticket_during_a_pause_or_when_switched_off(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let link = working_link(&mut admin).await;
    set_status(&app, link, "down", 60).await;
    sqlx::query(
        "INSERT INTO alert_pauses (id, link_id, ends_at) VALUES ($1, $2, now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(link)
    .execute(&app.pool)
    .await
    .unwrap();
    run(&app).await;
    assert!(tickets(&mut admin, link).await.is_empty());

    sqlx::query("DELETE FROM alert_pauses")
        .execute(&app.pool)
        .await
        .unwrap();
    let mut settings = admin.get("/api/ticket-options").await.expect(200)["settings"].clone();
    settings["link_down_type_id"] = Value::Null;
    admin
        .put("/api/ticket-settings", settings)
        .await
        .expect(200);
    run(&app).await;
    assert!(tickets(&mut admin, link).await.is_empty());
}
