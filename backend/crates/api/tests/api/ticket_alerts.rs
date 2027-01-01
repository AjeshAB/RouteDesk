//! Who is told what about tickets.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_project, add_ticket, id_of, join, status_change, ticket_option,
};

async fn run(app: &TestApp) {
    services::alerts::run_alerts(&app.ctx).await.unwrap();
}

/// Titles of a person's alerts that are still true, newest first.
async fn titles(client: &mut TestClient) -> Vec<String> {
    let list = client.get("/api/alerts?only_open=true").await.expect(200);
    let items = list["items"].as_array().unwrap();
    let subjects = items.iter().map(|item| item["subject"].as_str().unwrap());
    subjects.map(str::to_owned).collect()
}

/// A colleague who works on tickets.
async fn colleague(app: &TestApp, email: &str) -> (TestClient, Uuid) {
    let client = app
        .signed_in_with(email, &["tickets.view", "tickets.edit"])
        .await;
    let id = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(&app.pool)
        .await
        .unwrap();
    (client, id)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn people_hear_about_what_concerns_them(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (mut anna, anna_id) = colleague(&app, "anna@example.com").await;
    let (mut ben, ben_id) = colleague(&app, "ben@example.com").await;
    let id = add_ticket(&mut admin, "General request", "Hello").await;
    let code = admin.get(&format!("/api/tickets/{id}")).await.expect(200)["code"].clone();
    let code = code.as_str().unwrap();
    let team =
        ticket_option(&mut admin, "types", "General request").await["default_team_id"].clone();
    join(&app, &team, "anna@example.com", "employee").await;

    let body = json!({ "user_ids": [anna_id] });
    let path = format!("/api/tickets/{id}/assignees");
    admin.put(&path, body).await.expect(200);
    let following = format!("/api/tickets/{id}/following");
    let followed = ben.put(&following, Value::Null).await.expect(200);
    assert_eq!(followed["followers"][0]["id"], json!(ben_id));
    run(&app).await;
    assert_eq!(
        titles(&mut anna).await,
        [format!("Yours now: {code} Hello")]
    );
    assert!(titles(&mut ben).await.is_empty());
    let alert = anna.get("/api/alerts").await.expect(200)["items"][0].clone();
    assert_eq!(alert["ticket_id"], json!(id));
    assert!(alert["project_id"].is_null());

    // Ben follows and hears about the status. Anna changed it herself.
    let change = status_change(&mut anna, "Open", "In progress").await;
    let path = format!("/api/tickets/{id}/status");
    anna.post(&path, change).await.expect(200);
    run(&app).await;
    assert_eq!(
        titles(&mut ben).await,
        [format!("In progress: {code} Hello")]
    );

    // Once read, such a message is over.
    ben.post("/api/alerts/read", Value::Null).await.expect(204);
    run(&app).await;
    assert!(titles(&mut ben).await.is_empty());

    ben.delete(&following).await.expect(200);
    let entries = format!("/api/tickets/{id}/entries");
    let mention = json!({ "body": "@Ben please look", "mentioned_ids": [ben_id] });
    anna.post(&entries, mention).await.expect(201);
    run(&app).await;
    let told = ben.get("/api/alerts?only_open=true").await.expect(200);
    let message = told["items"][0]["message"].as_str().unwrap();
    assert!(message.starts_with("@Ben please look"), "{message}");

    let stranger = json!({ "body": "@Nobody", "mentioned_ids": [Uuid::nil()] });
    anna.post(&entries, stranger).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_waiting_customer_is_reported_until_answered(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (mut lead, _) = colleague(&app, "lead@example.com").await;
    let kind = ticket_option(&mut admin, "types", "General request").await;
    join(&app, &kind["default_team_id"], "lead@example.com", "lead").await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let body = json!({ "type_id": kind["id"], "project_id": project, "subject": "Help" });
    let raised = customer.post("/api/customer-tickets", body).await;
    let id = id_of(&raised.expect(201));
    run(&app).await;
    // Nobody has the ticket yet, so the lead of its team is told.
    assert_eq!(titles(&mut lead).await.len(), 1);
    assert!(titles(&mut lead).await[0].starts_with("Customer waits: "));
    assert!(titles(&mut customer).await.is_empty());
    assert!(app.mailer.sent().is_empty());

    let reply = json!({ "body": "We are on it", "is_public": true });
    let entries = format!("/api/tickets/{id}/entries");
    lead.post(&entries, reply).await.expect(201);
    run(&app).await;
    assert!(titles(&mut lead).await.is_empty());

    sqlx::query(
        "UPDATE tickets SET resolution_warn_at = now() - interval '2 hours',
                            resolution_due_at = now() - interval '1 hour'",
    )
    .execute(&app.pool)
    .await
    .unwrap();
    run(&app).await;
    assert!(titles(&mut lead).await[0].starts_with("Late: "));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn ticket_alerts_never_reach_customers(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut rule = json!({
        "is_on": true, "on_screen": true, "by_email": true,
        "recipients": { "contact_purposes": ["technical"] },
    });
    let path = "/api/alert-rules/ticket_late?owner_kind=company";
    admin.put(path, rule.clone()).await.expect(422);
    rule["recipients"] = json!({ "ticket_leads": true });
    admin.put(path, rule).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn following_needs_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_ticket(&mut admin, "General request", "Hello").await;
    let path = format!("/api/tickets/{id}/following");
    let mut stranger = app
        .signed_in_with("s@example.com", &["projects.view"])
        .await;
    stranger.put(&path, Value::Null).await.expect(403);
    let mut customer = app.customer_of("c@example.com", &[]).await;
    customer.put(&path, Value::Null).await.expect(403);
}
