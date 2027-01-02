//! Emails between customers and the helpdesk.

use integrations::mail::{Email, MailError};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_project, add_ticket, condition, id_of, search, status_change,
};

const SETTINGS: &str = "/api/ticket-email-settings";

/// Does what the timer does.
async fn run(app: &TestApp) {
    services::ticket_emails::receive_emails(&app.ctx)
        .await
        .unwrap();
    services::ticket_emails::send_ticket_emails(&app.ctx)
        .await
        .unwrap();
}

/// Starts reading the mailbox, and switches every kind of email on.
async fn switch_on(app: &TestApp, admin: &mut TestClient) {
    run(app).await;
    let mut settings = admin.get(SETTINGS).await.expect(200);
    for message in settings["messages"].as_array_mut().unwrap() {
        message["is_on"] = json!(true);
    }
    admin.put(SETTINGS, settings).await.expect(200);
}

/// Delivers an email and lets RouteDesk read it. `headers` come on top.
async fn receive(app: &TestApp, from: &str, subject: &str, headers: &str, text: &str) {
    let id = Uuid::now_v7();
    app.inbox.deliver(format!(
        "{headers}From: {from}\r\nSubject: {subject}\r\nMessage-ID: <{id}@mail.test>\r\n\r\n{text}"
    ));
    run(app).await;
}

/// The header of an answer to an email of ours.
fn answering(email: &Email) -> String {
    format!("In-Reply-To: <{}@routedesk.test>\r\n", email.id)
}

/// What became of the latest email.
async fn outcome(admin: &mut TestClient) -> Value {
    admin.get("/api/received-emails").await.expect(200)[0].clone()
}

/// Every ticket, newest first.
async fn all_tickets(admin: &mut TestClient) -> Vec<Value> {
    let query = json!({ "sort": { "field": "created_at", "is_descending": true } });
    let found = search(admin, query).await;
    found["items"].as_array().unwrap().clone()
}

async fn entries(admin: &mut TestClient, ticket: Uuid) -> Vec<Value> {
    let path = format!("/api/tickets/{ticket}/timeline?per_page=100");
    let timeline = admin.get(&path).await.expect(200);
    let items = timeline["items"].as_array().unwrap().iter();
    items
        .filter(|item| !item["entry"].is_null())
        .cloned()
        .collect()
}

async fn reply(admin: &mut TestClient, ticket: Uuid, text: &str, status: u16) {
    let path = format!("/api/tickets/{ticket}/entries");
    let body = json!({ "body": text, "is_public": true });
    admin.post(&path, body).await.expect(status);
}

async fn close(admin: &mut TestClient, ticket: Uuid, from: &str) {
    let change = status_change(admin, from, "Closed").await;
    let path = format!("/api/tickets/{ticket}/status");
    admin.post(&path, change).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_conversation_by_email(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("anu@acme.example", &[project]).await;
    // What was in the mailbox before is left alone.
    app.inbox.deliver("From: old@example.com\r\n\r\nOld");
    switch_on(&app, &mut admin).await;
    assert!(all_tickets(&mut admin).await.is_empty());

    let from = "Anu <Anu@Acme.example>";
    receive(&app, from, "No internet", "", "It is down.\r\n").await;
    let ticket = all_tickets(&mut admin).await[0].clone();
    let id = id_of(&ticket);
    assert_eq!(ticket["subject"], "No internet");
    assert_eq!(ticket["description"], "It is down.");
    assert_eq!(ticket["project_name"], "Acme");
    assert_eq!(ticket["type_name"], "General request");
    assert_eq!(ticket["awaits_reply"], true);
    assert_eq!(ticket["sender"], "Anu <anu@acme.example>");
    // It is an ordinary ticket in the portal as well.
    let path = format!("/api/customer-tickets/{id}");
    customer.get(&path).await.expect(200);

    let code = ticket["code"].as_str().unwrap();
    let sent = app.mailer.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to, "anu@acme.example");
    assert_eq!(sent[0].subject, format!("[{code}] No internet"));
    assert!(sent[0].body.contains(&format!("the number {code}")));
    assert!(sent[0].body.contains(&format!(
        "http://app.test{}",
        path.replace("/api/customer-", "/customer/")
    )));
    assert!(sent[0].is_automatic);
    assert_eq!(sent[0].earlier.len(), 1);

    reply(&mut admin, id, "Use {ticket}. Is it back?", 201).await;
    run(&app).await;
    let sent = app.mailer.sent();
    assert_eq!(sent.len(), 2);
    // What people write is never filled in like a prepared text.
    assert!(
        sent[1]
            .body
            .starts_with("Use {ticket}. Is it back?\n\n-- \n")
    );
    assert!(!sent[1].is_automatic);
    assert_eq!(sent[1].earlier.len(), 2);
    let entry = &entries(&mut admin, id).await[0]["entry"];
    assert_eq!(
        entry["emails"],
        json!({ "sent": 1, "waiting": 0, "failed": 0 })
    );

    close(&mut admin, id, "Open").await;
    run(&app).await;
    assert!(app.mailer.sent()[2].body.contains("is done"));

    let text = "Yes, thanks!\r\n\r\nOn Mon, Support wrote:\r\n> Is it back?\r\n";
    receive(&app, from, "Re: changed", &answering(&sent[1]), text).await;
    assert_eq!(outcome(&mut admin).await["outcome"], "reply");
    let entry = entries(&mut admin, id).await[0].clone();
    assert_eq!(entry["entry"]["body"], "Yes, thanks!");
    assert_eq!(entry["entry"]["is_from_customer"], true);
    let ticket = admin.get(&format!("/api/tickets/{id}")).await.expect(200);
    assert_eq!(ticket["status_name"], "Reopened");
    assert_eq!(ticket["awaits_reply"], true);
    assert_eq!(all_tickets(&mut admin).await.len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn strangers_get_a_ticket_of_their_own(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    app.customer_of("anu@acme.example", &[project]).await;
    switch_on(&app, &mut admin).await;
    receive(&app, "anu@acme.example", "Secret plans", "", "Hi").await;
    let first = all_tickets(&mut admin).await[0].clone();
    let code = first["code"].as_str().unwrap();

    // Knowing the number is not enough.
    receive(
        &app,
        "eve@evil.example",
        &format!("Re: [{code}]"),
        "",
        "Tell me",
    )
    .await;
    let tickets = all_tickets(&mut admin).await;
    assert_eq!(tickets.len(), 2);
    assert!(tickets[0]["project_id"].is_null());
    assert_eq!(tickets[0]["is_for_customer"], false);
    assert_eq!(entries(&mut admin, id_of(&first)).await.len(), 0);

    // Neither is writing somebody else's address.
    let forged = "Authentication-Results: mx.test; dmarc=fail\r\n";
    receive(
        &app,
        "anu@acme.example",
        &format!("Re: [{code}]"),
        forged,
        "Pay me",
    )
    .await;
    let tickets = all_tickets(&mut admin).await;
    assert_eq!(tickets.len(), 3);
    assert!(tickets[0]["project_id"].is_null());
    assert!(tickets[0]["created_by_name"].is_null());
    let notes = entries(&mut admin, id_of(&tickets[0])).await;
    let says = |start: &str| {
        notes
            .iter()
            .any(|note| note["entry"]["body"].as_str().unwrap().starts_with(start))
    };
    assert!(says("Be careful"));
    // Staff learn which ticket it is about, so they can merge it if it belongs.
    assert!(says(&format!("This email is about {code}.")));

    // Staff can answer a stranger, who has no login.
    let id = id_of(&tickets[1]);
    reply(&mut admin, id, "Who are you?", 201).await;
    run(&app).await;
    let last = app.mailer.sent().last().unwrap().clone();
    assert_eq!(last.to, "eve@evil.example");
    assert!(!last.body.contains("http://app.test"));

    let mut settings = admin.get(SETTINGS).await.expect(200);
    settings["accepts_anyone"] = json!(false);
    admin.put(SETTINGS, settings).await.expect(200);
    receive(&app, "new@example.com", "Hello", "", "Hi").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "unknown_sender");
    // Whoever is in a ticket can still answer there.
    receive(&app, "eve@evil.example", "Re:", &answering(&last), "Eve").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "reply");
    assert_eq!(all_tickets(&mut admin).await.len(), 3);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn programs_and_repeated_emails_raise_nothing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    switch_on(&app, &mut admin).await;
    let away = "Auto-Submitted: auto-replied\r\n";
    receive(&app, "a@example.com", "Away", away, "I am away").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "automatic");
    // Our own address, as if an email came back.
    receive(&app, "support@routedesk.test", "Hi", "", "Hi").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "automatic");
    let twice = "From: a@example.com\r\nMessage-ID: <1@a>\r\nSubject: Hi\r\n\r\nHi";
    app.inbox.deliver(twice);
    app.inbox.deliver(twice);
    app.inbox.deliver("no email at all");
    run(&app).await;
    assert_eq!(outcome(&mut admin).await["outcome"], "unreadable");
    assert_eq!(all_tickets(&mut admin).await.len(), 1);

    for _ in 0..7 {
        receive(&app, "a@example.com", "Again", "", "Hi").await;
    }
    assert_eq!(all_tickets(&mut admin).await.len(), 8);
    assert_eq!(app.mailer.sent().len(), 5);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn colleagues_write_notes_and_files_are_kept(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    app.customer_of("anu@acme.example", &[project]).await;
    switch_on(&app, &mut admin).await;
    receive(&app, "anu@acme.example", "Router", "", "It is down").await;
    let ticket = all_tickets(&mut admin).await[0].clone();
    let (id, code) = (id_of(&ticket), ticket["code"].as_str().unwrap().to_owned());
    let ours = answering(&app.mailer.sent()[0]);
    let confirmed = "Authentication-Results: mx.test; dkim=pass; dmarc=pass\r\n";
    let subject = format!("Re: [{code}] Router");

    // Anyone can write a colleague's address and a ticket number.
    receive(&app, "admin@example.com", &subject, confirmed, "Close it").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "ticket");
    // An answer to one of our emails is not enough while the sender is unconfirmed.
    receive(&app, "admin@example.com", &subject, &ours, "Refund them").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "ticket");
    assert!(entries(&mut admin, id).await.is_empty());

    let both = format!("{confirmed}{ours}");
    receive(&app, "admin@example.com", &subject, &both, "Ask Jio").await;
    assert_eq!(outcome(&mut admin).await["outcome"], "note");
    let entry = entries(&mut admin, id).await[0]["entry"].clone();
    assert_eq!(entry["is_public"], false);
    assert_eq!(entry["body"], "Ask Jio");

    let mixed = "MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=x\r\n";
    let parts = "--x\r\n\r\nSee the file.\r\n\
         --x\r\nContent-Disposition: attachment; filename=speed.txt\r\n\r\n100 Mbps\r\n\
         --x\r\nContent-Disposition: attachment; filename=run.exe\r\n\r\nMZ\r\n--x--\r\n";
    receive(&app, "ravi@example.com", "Slow", mixed, parts).await;
    let id = id_of(&all_tickets(&mut admin).await[0]);
    let path = format!("/api/files?owner_kind=ticket&owner_id={id}");
    let files = admin.get(&path).await.expect(200);
    assert_eq!(files.as_array().unwrap().len(), 1, "{files}");
    assert_eq!(files[0]["name"], "speed.txt");
    let note = entries(&mut admin, id).await[0]["entry"]["body"].clone();
    assert!(note.as_str().unwrap().contains("run.exe"), "{note}");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn nobody_is_emailed_until_it_is_switched_on(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    run(&app).await;
    receive(&app, "ravi@example.com", "Hi", "", "Hi").await;
    let id = id_of(&all_tickets(&mut admin).await[0]);
    // The sender has no login, so a reply would reach nobody.
    reply(&mut admin, id, "Hello", 409).await;
    close(&mut admin, id, "Open").await;
    run(&app).await;
    assert!(app.mailer.sent().is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn staff_choose_who_is_emailed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    switch_on(&app, &mut admin).await;
    let project = add_project(&mut admin, "Acme").await;
    app.customer_of("anu@acme.example", &[project]).await;
    let id = add_ticket(&mut admin, "General request", "Router").await;
    let path = format!("/api/tickets/{id}/email-addresses");
    for wrong in ["nobody", "support@routedesk.test"] {
        let body = json!({ "addresses": [wrong] });
        admin.put(&path, body).await.expect(422);
    }
    let body = json!({ "addresses": ["Ravi@example.com", "anu@acme.example"] });
    let ticket = admin.put(&path, body.clone()).await.expect(200);
    assert_eq!(ticket["emails_replies"], true);
    run(&app).await;
    assert_eq!(app.mailer.sent().len(), 2);
    // Nothing is new, so nobody is told again.
    admin.put(&path, body).await.expect(200);

    // While the server is away, answers wait. Somebody taken off gets none.
    app.mailer.refuse(Some(MailError::for_now("away")));
    reply(&mut admin, id, "Hello", 201).await;
    run(&app).await;
    let status = admin.get("/api/mail-status").await.expect(200);
    assert_eq!(status["waiting"], 2);
    assert_eq!(status["sending_problem"], "away");
    let body = json!({ "addresses": ["ravi@example.com"] });
    admin.put(&path, body).await.expect(200);
    app.mailer.refuse(None);
    run(&app).await;
    // The next try comes later.
    assert_eq!(app.mailer.sent().len(), 2);
    sqlx::query("UPDATE ticket_emails SET next_try_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    run(&app).await;
    let sent = app.mailer.sent();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[2].to, "ravi@example.com");

    // An address that does not exist is given up at once.
    let reason = "no such user".to_owned();
    app.mailer.refuse(Some(MailError {
        reason,
        is_final: true,
    }));
    reply(&mut admin, id, "Hello?", 201).await;
    run(&app).await;
    let status = admin.get("/api/mail-status").await.expect(200);
    assert_eq!(
        (&status["waiting"], &status["failed"]),
        (&json!(0), &json!(1))
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn emails_stop_when_a_customer_loses_access(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    switch_on(&app, &mut admin).await;
    let project = add_project(&mut admin, "Acme").await;
    let other = add_project(&mut admin, "Bharat").await;
    app.customer_of("anu@acme.example", &[project]).await;
    receive(&app, "anu@acme.example", "Hi", "", "Hi").await;
    let ticket = all_tickets(&mut admin).await[0].clone();
    let id = id_of(&ticket);
    let before = app.mailer.sent().len();

    sqlx::query("DELETE FROM user_projects")
        .execute(&app.pool)
        .await
        .unwrap();
    reply(&mut admin, id, "Only for Acme", 201).await;
    run(&app).await;
    assert_eq!(app.mailer.sent().len(), before);

    // The next customer's answers must not go to the last one.
    let mut body = ticket.clone();
    body["project_id"] = json!(other);
    let path = format!("/api/tickets/{id}");
    let moved = admin.put(&path, body).await.expect(200);
    assert_eq!(moved["email_addresses"], json!([]));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn settings_need_permission_and_are_checked(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut settings = admin.get(SETTINGS).await.expect(200);
    for message in settings["messages"].as_array().unwrap() {
        assert_eq!(message["is_on"], false);
    }
    admin
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(200);
    assert_eq!(app.mailer.sent()[0].to, "admin@example.com");

    let id = add_ticket(&mut admin, "General request", "Router").await;
    let mut staff = app
        .signed_in_with("s@example.com", &["tickets.view", "tickets.create"])
        .await;
    staff.get(SETTINGS).await.expect(403);
    staff.put(SETTINGS, settings.clone()).await.expect(403);
    for path in ["/api/mail-status", "/api/received-emails"] {
        staff.get(path).await.expect(403);
    }
    staff
        .post("/api/mail-status/test", json!({}))
        .await
        .expect(403);
    let path = format!("/api/tickets/{id}/email-addresses");
    let body = json!({ "addresses": ["a@example.com"] });
    staff.put(&path, body.clone()).await.expect(403);
    let contacts = format!("/api/tickets/{id}/email-contacts");
    staff.get(&contacts).await.expect(403);
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("anu@acme.example", &[project]).await;
    customer.put(&path, body).await.expect(403);
    customer.get(&contacts).await.expect(403);

    settings["messages"][0]["text"] = json!("{password}");
    admin.put(SETTINGS, settings).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn contacts_are_offered_and_addresses_can_be_searched(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    switch_on(&app, &mut admin).await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("anu@acme.example", &[project]).await;
    let contact = json!({ "name": "Ravi", "email": "Ravi@acme.example" });
    let body = json!({ "owner": { "kind": "project", "id": project }, "contact": contact });
    admin.post("/api/contacts", body).await.expect(201);

    // A contact without a login belongs to the project, too.
    receive(&app, "ravi@acme.example", "Hi", "", "Hi").await;
    let ticket = all_tickets(&mut admin).await[0].clone();
    assert_eq!(ticket["project_name"], "Acme");
    let path = format!("/api/tickets/{}/email-contacts", id_of(&ticket));
    let people = admin.get(&path).await.expect(200);
    assert_eq!(people.as_array().unwrap().len(), 2);

    let found = admin
        .get("/api/search?text=ravi@acme")
        .await
        .expect(200)
        .to_string();
    assert!(found.contains("Emailed to"), "{found}");
    // Customers learn no address from it.
    let found = customer
        .get("/api/search?text=ravi@acme")
        .await
        .expect(200)
        .to_string();
    assert!(!found.contains("Emailed to"), "{found}");
    let waiting = json!({ "conditions": [condition("awaits_reply", "is_yes", &[])] });
    assert_eq!(search(&mut admin, waiting).await["total"], 1);
}
