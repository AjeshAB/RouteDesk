//! Time targets, working hours, and the clock of tickets.

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_project, add_ticket, condition, id_of, search, status_change,
    ticket_details, ticket_option,
};

/// The calendar that counts every minute.
async fn day_and_night(client: &mut TestClient) -> Value {
    let all = client.get("/api/work-calendars").await.expect(200);
    let found = all.as_array().unwrap().iter();
    found
        .clone()
        .find(|item| item["name"] == "Day and night")
        .unwrap()["id"]
        .clone()
}

async fn ticket(client: &mut TestClient, id: Uuid) -> Value {
    client.get(&format!("/api/tickets/{id}")).await.expect(200)
}

/// Minutes from now until a time of the ticket.
fn minutes_left(ticket: &Value, field: &str) -> i64 {
    let due: DateTime<Utc> = ticket["times"][field].as_str().unwrap().parse().unwrap();
    (due - Utc::now() + TimeDelta::seconds(30)).num_minutes()
}

/// Makes the clock of a ticket start earlier, as if time had gone by.
async fn age(app: &TestApp, id: Uuid, minutes: i32) {
    sqlx::query(
        "UPDATE tickets SET clock_started_at = clock_started_at - make_interval(mins => $2),
                            clock_is_stale = TRUE WHERE id = $1",
    )
    .bind(id)
    .bind(minutes)
    .execute(&app.pool)
    .await
    .unwrap();
    services::tickets::run_ticket_timer(&app.ctx).await.unwrap();
}

async fn change_status(client: &mut TestClient, id: Uuid, from: &str, to: &str) {
    let mut change = status_change(client, from, to).await;
    change["note"] = json!("Waiting for the ISP");
    change["details"] = json!({ "cause": "Fibre cut" });
    let path = format!("/api/tickets/{id}/status");
    client.post(&path, change).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_ticket_counts_its_time_without_pauses(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    // At the start, a link that is down has four hours, day and night.
    let id = add_ticket(&mut admin, "Link down", "No internet").await;
    let new = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&new, "resolution_due_at"), 240);
    assert_eq!(new["times"]["state"], "on_time");
    // Nobody waits for a reply to a ticket that no customer sees.
    assert!(new["times"]["first_reply_due_at"].is_null());

    age(&app, id, 200).await;
    let near = ticket(&mut admin, id).await;
    assert_eq!(near["times"]["state"], "soon");
    assert_eq!(minutes_left(&near, "next_due_at"), 40);

    change_status(&mut admin, id, "Open", "Postponed").await;
    let paused = ticket(&mut admin, id).await;
    assert!(paused["times"]["state"].is_null());
    assert!(paused["times"]["next_due_at"].is_null());
    change_status(&mut admin, id, "Postponed", "In progress").await;
    let resumed = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&resumed, "next_due_at"), 40);

    age(&app, id, 60).await;
    let late = condition("time_state", "is_any_of", &["soon", "late"]);
    let found = search(&mut admin, json!({ "conditions": [late] })).await;
    assert_eq!(found["items"][0]["times"]["state"], "late");
    let sorted = json!({ "sort": { "field": "due_at", "is_descending": false } });
    assert_eq!(search(&mut admin, sorted).await["total"], 1);

    change_status(&mut admin, id, "In progress", "Closed").await;
    let done = ticket(&mut admin, id).await;
    assert!(done["times"]["state"].is_null());
    let due: DateTime<Utc> = done["times"]["resolution_due_at"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(due < Utc::now(), "it was late and stays so");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_first_reply_counts_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut details = ticket_details(&mut admin, "Link down", "No internet").await;
    details["project_id"] = json!(project);
    details["is_for_customer"] = json!(true);
    let id = id_of(&admin.post("/api/tickets", details).await.expect(201));
    let new = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&new, "next_due_at"), 30);

    let entries = format!("/api/tickets/{id}/entries");
    let note = json!({ "body": "Rang the ISP" });
    admin.post(&entries, note).await.expect(201);
    let noted = ticket(&mut admin, id).await;
    assert!(noted["times"]["first_replied_at"].is_null());

    let reply = json!({ "body": "We are on it", "is_public": true });
    admin.post(&entries, reply.clone()).await.expect(201);
    let first = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&first, "next_due_at"), 240);
    admin.post(&entries, reply).await.expect(201);
    let second = ticket(&mut admin, id).await;
    let replied = |ticket: &Value| ticket["times"]["first_replied_at"].clone();
    assert!(replied(&first).is_string());
    assert_eq!(replied(&first), replied(&second));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_closest_target_counts_and_open_tickets_follow_it(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut details = ticket_details(&mut admin, "Link down", "No internet").await;
    details["project_id"] = json!(project);
    let id = id_of(&admin.post("/api/tickets", details).await.expect(201));

    let mut target = json!({
        "project_id": project, "type_id": null, "priority_id": null,
        "calendar_id": day_and_night(&mut admin).await,
        "first_reply_minutes": null, "resolution_minutes": 60,
    });
    let created = admin.post("/api/ticket-targets", target.clone()).await;
    let created = created.expect(201);
    assert_eq!(created["project_name"], "Acme");
    let now = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&now, "resolution_due_at"), 60);

    admin
        .post("/api/ticket-targets", target.clone())
        .await
        .expect(422);
    target["resolution_minutes"] = json!(90);
    let path = format!("/api/ticket-targets/{}", id_of(&created));
    admin.put(&path, target.clone()).await.expect(200);
    let now = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&now, "resolution_due_at"), 90);
    admin.delete(&path).await.expect(204);
    let now = ticket(&mut admin, id).await;
    assert_eq!(minutes_left(&now, "resolution_due_at"), 240);

    target["resolution_minutes"] = Value::Null;
    admin.post("/api/ticket-targets", target).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn working_hours_can_be_changed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut calendar = json!({
        "name": "Mornings", "time_zone": "Asia/Kolkata", "is_always": false,
        "hours": [{ "weekday": 1, "from": "09:00:00", "to": "13:00:00" }],
        "holidays": [{ "day": "2027-01-26", "name": "Republic Day" }],
    });
    let created = admin.post("/api/work-calendars", calendar.clone()).await;
    let created = created.expect(201);
    assert_eq!(created["holidays"][0]["name"], "Republic Day");
    let path = format!("/api/work-calendars/{}", id_of(&created));
    calendar["holidays"] = json!([]);
    let changed = admin.put(&path, calendar.clone()).await.expect(200);
    assert_eq!(changed["holidays"], json!([]));
    calendar["hours"] = json!([{ "weekday": 1, "from": "13:00:00", "to": "09:00:00" }]);
    admin.put(&path, calendar).await.expect(422);

    let kind = ticket_option(&mut admin, "types", "General request").await;
    let target = json!({
        "project_id": null, "type_id": kind["id"], "priority_id": null,
        "calendar_id": created["id"], "first_reply_minutes": 60, "resolution_minutes": null,
    });
    let target = admin.post("/api/ticket-targets", target).await.expect(201);
    admin.delete(&path).await.expect(409);
    let target = format!("/api/ticket-targets/{}", id_of(&target));
    admin.delete(&target).await.expect(204);
    admin.delete(&path).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn time_settings_need_their_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let all = ["tickets.view", "tickets.edit", "tickets.assign"];
    let mut agent = app.signed_in_with("agent@example.com", &all).await;
    let mut customer = app.customer_of("c@example.com", &[]).await;
    for path in ["/api/ticket-targets", "/api/work-calendars"] {
        agent.get(path).await.expect(403);
        customer.get(path).await.expect(403);
    }
    let calendar = json!({ "name": "Mine", "time_zone": "UTC", "is_always": true });
    agent
        .post("/api/work-calendars", calendar)
        .await
        .expect(403);
}
