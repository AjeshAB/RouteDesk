//! The mail log: every email that was sent or read.

use std::time::Duration;

use integrations::mail::MailError;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_project};

const LOG: &str = "/api/mail-logs";

/// Does what the mail timer does.
async fn run(app: &TestApp) {
    services::ticket_emails::receive_emails(&app.ctx)
        .await
        .unwrap();
    services::ticket_emails::send_ticket_emails(&app.ctx)
        .await
        .unwrap();
}

/// Starts reading the mailbox, and switches every kind of ticket email on.
async fn switch_on(app: &TestApp, admin: &mut TestClient) {
    run(app).await;
    let path = "/api/ticket-email-settings";
    let mut settings = admin.get(path).await.expect(200);
    for message in settings["messages"].as_array_mut().unwrap() {
        message["is_on"] = json!(true);
    }
    admin.put(path, settings).await.expect(200);
}

/// Delivers an email and lets RouteDesk read it.
async fn receive(app: &TestApp, from: &str, subject: &str, text: &str) {
    let id = Uuid::now_v7();
    app.inbox.deliver(format!(
        "From: {from}\r\nSubject: {subject}\r\nMessage-ID: <{id}@mail.test>\r\n\r\n{text}"
    ));
    run(app).await;
}

/// The lines that a query finds.
async fn lines(admin: &mut TestClient, query: &str) -> Vec<Value> {
    let found = admin.get(&format!("{LOG}{query}")).await.expect(200);
    assert_eq!(
        found["total"].as_u64().unwrap() as usize,
        found["items"].as_array().unwrap().len()
    );
    found["items"].as_array().unwrap().clone()
}

/// Lets the emails that wait be tried again at once.
async fn make_due(app: &TestApp) {
    sqlx::query("UPDATE ticket_emails SET next_try_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn every_email_is_in_the_log(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    app.customer_of("anu@acme.example", &[project]).await;
    switch_on(&app, &mut admin).await;

    receive(&app, "Anu <anu@acme.example>", "No internet", "It is down.").await;
    let all = lines(&mut admin, "").await;
    assert_eq!(all.len(), 2);
    let by = |direction: &str| {
        all.iter()
            .find(|line| line["direction"] == direction)
            .unwrap()
    };
    let (sent, received) = (by("sent"), by("received"));
    assert_eq!(received["kind"], "ticket");
    assert_eq!(received["detail"], "ticket");
    assert_eq!(received["status"], "received");
    assert_eq!(received["from_address"], "anu@acme.example");
    assert_eq!(received["subject"], "No internet");
    assert_eq!(received["project_name"], "Acme");
    let code = received["ticket_code"].as_str().unwrap().to_owned();
    let ticket = received["ticket_id"].as_str().unwrap().to_owned();

    assert_eq!(sent["kind"], "ticket");
    assert_eq!(sent["detail"], "received");
    assert_eq!(sent["status"], "sent");
    assert_eq!(sent["tries"], 1);
    assert_eq!(sent["from_address"], "support@routedesk.test");
    assert_eq!(sent["to_address"], "anu@acme.example");
    assert_eq!(sent["subject"], format!("[{code}] No internet"));
    assert_eq!(sent["ticket_code"], code.as_str());
    assert!(sent["sent_at"].is_string());
    assert!(sent.get("body").is_none(), "the text is never kept");

    // A mail server that is away leaves the email waiting, with the reason.
    app.mailer
        .refuse(Some(MailError::for_now("the server is away")));
    let reply = json!({ "body": "Is it back?", "is_public": true });
    let path = format!("/api/tickets/{ticket}/entries");
    admin.post(&path, reply).await.expect(201);
    run(&app).await;
    let waiting = &lines(&mut admin, "?status=queued").await[0];
    assert_eq!(waiting["detail"], "replied");
    assert_eq!(waiting["tries"], 1);
    assert_eq!(waiting["problem"], "the server is away");

    // One that the server refuses for good is given up.
    app.mailer.refuse(Some(MailError {
        reason: "no such mailbox".to_owned(),
        is_final: true,
    }));
    make_due(&app).await;
    run(&app).await;
    let failed = lines(&mut admin, "?status=failed").await;
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["id"], waiting["id"]);
    assert_eq!(failed[0]["tries"], 2);
    assert_eq!(failed[0]["problem"], "no such mailbox");
    assert!(lines(&mut admin, "?status=queued").await.is_empty());

    let detail = admin
        .get(&format!("{LOG}/{}", waiting["id"].as_str().unwrap()))
        .await
        .expect(200);
    assert_eq!(detail["status"], "failed");
    admin
        .get(&format!("{LOG}/{}", Uuid::now_v7()))
        .await
        .expect(404);

    assert_eq!(lines(&mut admin, "?direction=received").await.len(), 1);
    assert_eq!(lines(&mut admin, &format!("?search={code}")).await.len(), 3);
    assert_eq!(lines(&mut admin, "?search=ACME.example").await.len(), 3);
    assert!(lines(&mut admin, "?kind=alert").await.is_empty());

    let summary = admin.get(&format!("{LOG}/summary")).await.expect(200);
    assert_eq!(summary["failed"], 1);
    assert_eq!(summary["queued"], 0);
    assert_eq!(summary["sent_today"], 1);
    assert_eq!(summary["received_today"], 1);
    assert_eq!(summary["latest"].as_array().unwrap().len(), 3);
    assert_eq!(summary["latest"][0]["status"], "failed");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_password_reset_is_logged_without_its_link(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    app.visitor()
        .post(
            "/api/auth/forgot-password",
            json!({ "email": "admin@example.com" }),
        )
        .await
        .expect(204);
    // The email goes out in the background.
    let mut found = Vec::new();
    for _ in 0..50 {
        found = lines(&mut admin, "?kind=password_reset&status=sent").await;
        if !found.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["to_address"], "admin@example.com");
    assert_eq!(found[0]["subject"], "Reset your RouteDesk password");
    let token = app.mailer.sent()[0]
        .body
        .split_once("#token=")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap()
        .to_owned();
    let stored: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(mail_logs)::text FROM mail_logs")
            .fetch_all(&app.pool)
            .await
            .unwrap();
    assert!(stored.iter().all(|line| !line.contains(&token)));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_test_email_that_fails_is_logged_with_the_reason(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    app.mailer
        .refuse(Some(MailError::for_now("connection refused")));
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(409);
    let found = lines(&mut admin, "?kind=test_email").await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["status"], "failed");
    assert_eq!(found[0]["problem"], "connection refused");

    app.mailer.refuse(None);
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    assert_eq!(
        lines(&mut admin, "?kind=test_email&status=sent")
            .await
            .len(),
        1
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_email_for_an_address_that_was_removed_is_cancelled(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    switch_on(&app, &mut admin).await;
    receive(&app, "ravi@example.com", "Slow link", "Please look.").await;
    let ticket = lines(&mut admin, "?direction=received").await[0]["ticket_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = format!("/api/tickets/{ticket}/email-addresses");
    let both = json!({ "addresses": ["ravi@example.com", "mira@example.com"] });
    admin.put(&path, both).await.expect(200);
    let only_ravi = json!({ "addresses": ["ravi@example.com"] });
    admin.put(&path, only_ravi).await.expect(200);

    let cancelled = lines(&mut admin, "?status=cancelled").await;
    assert_eq!(cancelled.len(), 1);
    assert_eq!(cancelled[0]["to_address"], "mira@example.com");
    assert!(cancelled[0]["problem"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn days_count_in_the_time_zone_of_the_company(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    // 2 June in India, still 1 June in London.
    sqlx::query("UPDATE mail_logs SET created_at = '2026-06-01 20:00:00+00'")
        .execute(&app.pool)
        .await
        .unwrap();
    assert_eq!(
        lines(&mut admin, "?from=2026-06-02&to=2026-06-02")
            .await
            .len(),
        1
    );
    assert!(lines(&mut admin, "?to=2026-06-01").await.is_empty());
    assert_eq!(lines(&mut admin, "?from=2026-06-01").await.len(), 1);
    admin
        .get(&format!("{LOG}?from=2026-06-03&to=2026-06-02"))
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn old_lines_are_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    sqlx::query(
        "UPDATE mail_logs SET created_at = now() - INTERVAL '91 days'
         WHERE id = (SELECT id FROM mail_logs ORDER BY created_at LIMIT 1)",
    )
    .execute(&app.pool)
    .await
    .unwrap();
    let removed = services::mail_logs::delete_old_mail_logs(&app.ctx)
        .await
        .unwrap();
    assert_eq!(removed, 1);
    assert_eq!(lines(&mut admin, "").await.len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_people_with_the_permission_see_the_log(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    let id = lines(&mut admin, "").await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let project = add_project(&mut admin, "Acme").await;

    let mut settings_admin = app
        .signed_in_with("t@example.com", &["tickets.view", "tickets.configure"])
        .await;
    let mut customer = app.customer_of("anu@acme.example", &[project]).await;
    for client in [&mut settings_admin, &mut customer] {
        client.get(LOG).await.expect(403);
        client.get(&format!("{LOG}/summary")).await.expect(403);
        client.get(&format!("{LOG}/{id}")).await.expect(403);
    }
    app.visitor().get(LOG).await.expect(401);

    let mut reader = app
        .signed_in_with("m@example.com", &["mail_logs.view"])
        .await;
    reader.get(LOG).await.expect(200);
    reader.get(&format!("{LOG}/{id}")).await.expect(200);
}
