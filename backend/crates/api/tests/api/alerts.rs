//! Alerts: whose rule counts, who is told, and when they are left alone.

use chrono::{Days, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_billed_project, add_charge, add_link, add_location, add_project,
    add_seller, id_of, link_details, quarterly, run_billing, today,
};

/// Tells these people on screen and by email, without anything else.
fn rule(conditions: Value, recipients: Value) -> Value {
    json!({
        "is_on": true, "on_screen": true, "by_email": true,
        "conditions": conditions, "recipients": recipients,
    })
}

/// Address of the company's rule for an event.
fn company_rule(event: &str) -> String {
    format!("/api/alert-rules/{event}?owner_kind=company")
}

/// Does what the timer does.
async fn run(app: &TestApp) {
    services::alerts::run_alerts(&app.ctx).await.unwrap();
    services::alerts::send_alert_emails(&app.ctx).await.unwrap();
}

/// Addresses that got an email so far, in order.
fn addresses(app: &TestApp) -> Vec<String> {
    let mut sent: Vec<_> = app.mailer.sent().into_iter().map(|it| it.to).collect();
    sent.sort();
    sent
}

/// A link that was promised `days_ago` and is not live. Returns its location too.
async fn add_late_link(client: &mut TestClient, days_ago: u64) -> (Uuid, Uuid, Uuid) {
    let project = add_project(client, "Acme").await;
    let location = add_location(client, project, "Kochi").await;
    let link = add_link(client, location, "Primary").await;
    let mut details = link_details(client, "Primary").await;
    details["details"] = json!({ "promised_date": today() - Days::new(days_ago) });
    client
        .put(&format!("/api/links/{link}"), details)
        .await
        .expect(200);
    (project, location, link)
}

/// The person's alerts.
async fn mine(client: &mut TestClient) -> Value {
    client.get("/api/alerts").await.expect(200)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_late_installation_is_reported_once_and_closes_by_itself(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, _, link) = add_late_link(&mut admin, 2).await;
    run(&app).await;
    run(&app).await;

    // The starting rules tell staff on screen and email nobody.
    let list = mine(&mut admin).await;
    assert_eq!((&list["total"], &list["unread"]), (&json!(1), &json!(1)));
    let alert = &list["items"][0];
    assert_eq!(alert["subject"], "Installation is late: Jio at Kochi");
    assert!(
        alert["message"]
            .as_str()
            .unwrap()
            .contains("Project: Acme\nLocation: Kochi\nLink: K-0001, Jio")
    );
    assert!(addresses(&app).is_empty());
    admin
        .post("/api/alerts/read", Value::Null)
        .await
        .expect(204);
    assert_eq!(mine(&mut admin).await["unread"], 0);

    sqlx::query("UPDATE links SET stage = 'live', live_on = current_date WHERE id = $1")
        .bind(link)
        .execute(&app.pool)
        .await
        .unwrap();
    run(&app).await;
    let closed = &mine(&mut admin).await["items"][0];
    assert!(closed["closed_at"].is_string());
    let open = admin.get("/api/alerts?only_open=true").await.expect(200);
    assert_eq!(open["total"], 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_closest_rule_counts_until_it_is_reset(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, location, link) = add_late_link(&mut admin, 2).await;
    let late = |email: &str| {
        let recipients = json!({ "emails": [email] });
        rule(json!({ "days_late": 1 }), recipients)
    };
    let event = "installation_late";
    admin
        .put(&company_rule(event), late("company@example.com"))
        .await
        .expect(204);
    let location_rule = format!("/api/alert-rules/{event}?owner_kind=location&owner_id={location}");
    admin
        .put(&location_rule, late("kochi@example.com"))
        .await
        .expect(204);

    let rules = admin
        .get(&format!("/api/alert-rules?owner_kind=link&owner_id={link}"))
        .await
        .expect(200);
    let rules = rules.as_array().unwrap();
    assert_eq!(rules.len(), 16);
    let source = |event: &str| {
        let found = rules.iter().find(|it| it["event"]["event"] == event);
        found.unwrap()["source"]["kind"].clone()
    };
    assert_eq!(source(event), "location");
    assert_eq!(source("link_down"), "company");

    run(&app).await;
    assert_eq!(addresses(&app), ["kochi@example.com"]);
    let log = admin.get("/api/mail-logs?kind=alert").await.expect(200);
    assert_eq!(log["total"], 1);
    assert_eq!(log["items"][0]["status"], "sent");
    assert_eq!(log["items"][0]["detail"], event);
    assert_eq!(
        log["items"][0]["subject"],
        "Installation is late: Jio at Kochi"
    );
    assert_eq!(log["items"][0]["project_name"], "Acme");

    admin.delete(&location_rule).await.expect(204);
    admin.delete(&location_rule).await.expect(404);
    // Without the company's rule there would be none at all.
    admin.delete(&company_rule(event)).await.expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn contacts_hear_only_about_their_own_project(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let ends = today() + Days::new(5);
    for name in ["Acme", "Beta"] {
        let id = add_project(&mut admin, name).await;
        let contract_end = if name == "Acme" {
            ends
        } else {
            ends + Days::new(300)
        };
        let body = json!({
            "name": name, "status": "active", "details": { "contract_end": contract_end },
        });
        admin
            .put(&format!("/api/projects/{id}"), body)
            .await
            .expect(200);
        for purpose in ["Billing", "Technical"] {
            let contact = json!({
                "owner": { "kind": "project", "id": id },
                "contact": {
                    "name": purpose, "purpose": format!("{purpose} contact"),
                    "email": format!("{purpose}@{name}.example.com"),
                },
            });
            admin.post("/api/contacts", contact).await.expect(201);
        }
    }
    // A customer's role cannot be told, because it reaches every customer.
    let customers = app.role_id("Customer").await;
    app.customer_of("login@acme.example.com", &[]).await;
    let recipients = json!({ "contact_purposes": ["billing"], "role_ids": [customers] });
    admin
        .put(
            &company_rule("date_ending"),
            rule(json!({ "days_before": [30, 7] }), recipients),
        )
        .await
        .expect(204);
    run(&app).await;
    assert_eq!(addresses(&app), ["billing@acme.example.com"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_unpaid_invoice_is_followed_up(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_seller(&mut admin).await;
    let rules = json!({ "is_auto_issue": true, "due_days": 0 });
    let billed = add_billed_project(&pool, &mut admin, "Acme", "KL", rules).await;
    let price = crate::support::quarterly(&mut admin, "Internet plan", 100_000).await;
    add_charge(&mut admin, billed.link, price).await;
    let invoice = run_billing(&mut admin, billed.project).await[0];
    // Overdue for 8 days, so the message for 7 days is the one that is due.
    sqlx::query("UPDATE invoices SET due_on = due_on - 8 WHERE id = $1")
        .bind(invoice)
        .execute(&pool)
        .await
        .unwrap();
    run(&app).await;
    let alert = &mine(&mut admin).await["items"][0];
    assert_eq!(alert["invoice_id"], json!(invoice));
    let message = alert["message"].as_str().unwrap();
    assert!(message.starts_with("INR 3540.00 of Invoice "), "{message}");
    assert!(message.contains("8 days ago"), "{message}");

    let payment = json!({ "paid_on": today(), "method": "upi", "amount": 354_000 });
    admin
        .post(&format!("/api/invoices/{invoice}/payments"), payment)
        .await
        .expect(201);
    run(&app).await;
    assert!(mine(&mut admin).await["items"][0]["closed_at"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn reminders_stop_when_somebody_takes_care(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    add_late_link(&mut admin, 2).await;
    let mut rule = rule(
        json!({ "days_late": 1 }),
        json!({ "emails": ["first@example.com"], "role_ids": [app.role_id("Admin").await] }),
    );
    rule["repeat_minutes"] = json!(60);
    rule["escalation"] = json!({
        "after_minutes": 30, "recipients": { "emails": ["boss@example.com"] },
    });
    admin
        .put(&company_rule("installation_late"), rule)
        .await
        .expect(204);
    let wait = async |minutes: f64| {
        sqlx::query(
            "UPDATE alerts SET first_sent_at = first_sent_at - $1 * interval '1 minute',
                               last_sent_at = last_sent_at - $1 * interval '1 minute'",
        )
        .bind(minutes)
        .execute(&app.pool)
        .await
        .unwrap();
        run(&app).await;
        let all = addresses(&app);
        let count = |name: &str| all.iter().filter(|it| it.starts_with(name)).count();
        (count("first"), count("boss"))
    };
    run(&app).await;
    assert_eq!(wait(10.0).await, (1, 0));
    assert_eq!(wait(25.0).await, (1, 1));
    assert_eq!(wait(30.0).await, (2, 1));

    let id = id_of(&mine(&mut admin).await["items"][0]);
    let take = format!("/api/alerts/{id}/take");
    // Only people who were told can take it.
    let mut stranger = app
        .signed_in_with("s@example.com", &["alerts.view", "alerts.edit"])
        .await;
    stranger.post(&take, Value::Null).await.expect(404);
    admin.post(&take, Value::Null).await.expect(204);
    assert!(mine(&mut admin).await["items"][0]["taken_by_name"].is_string());
    assert_eq!(wait(600.0).await, (2, 1));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_pause_holds_alerts_back(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (project, _, link) = add_late_link(&mut admin, 2).await;
    let pauses =
        |kind: &str, id: Uuid| format!("/api/alert-pauses?owner_kind={kind}&owner_id={id}");
    let until = |hours: i64| json!({ "ends_at": Utc::now() + TimeDelta::hours(hours) });
    let path = pauses("project", project);
    admin.post(&path, until(-1)).await.expect(422);
    admin.post(&path, until(2)).await.expect(204);
    run(&app).await;
    assert_eq!(mine(&mut admin).await["total"], 0);

    // The link's page shows the pause of its project.
    let running = admin.get(&pauses("link", link)).await.expect(200);
    let id = id_of(&running[0]);
    admin
        .delete(&format!("/api/alert-pauses/{id}"))
        .await
        .expect(204);
    run(&app).await;
    assert_eq!(mine(&mut admin).await["total"], 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rules_need_their_permission_and_make_sense(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut viewer = app.signed_in_with("v@example.com", &["alerts.view"]).await;
    viewer.get("/api/alert-recipients").await.expect(200);
    let path = company_rule("installation_late");
    let change = rule(
        json!({ "days_late": 1 }),
        json!({ "emails": ["a@example.com"] }),
    );
    viewer.put(&path, change.clone()).await.expect(403);
    let pause = json!({ "ends_at": Utc::now() + TimeDelta::hours(1) });
    viewer
        .post("/api/alert-pauses?owner_kind=company", pause)
        .await
        .expect(403);
    let mut nobody = app.signed_in_with("n@example.com", &["links.view"]).await;
    nobody
        .get("/api/alert-rules?owner_kind=company")
        .await
        .expect(403);
    nobody.get("/api/alert-recipients").await.expect(403);

    let mut admin = app.admin().await;
    let mut empty = change;
    empty["recipients"] = json!({});
    let error = admin.put(&path, empty).await.expect(422);
    assert!(error["fields"]["recipients"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn staff_hear_what_isps_have_to_be_paid(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    for kind in ["Internet plan", "Static IP"] {
        let mut cost = quarterly(&mut admin, kind, 100_000).await;
        cost["side"] = json!("isp");
        add_charge(&mut admin, acme.link, cost).await;
    }
    run(&app).await;
    run(&app).await;

    // Both are paid on the same day, so one alert is enough.
    let list = mine(&mut admin).await;
    assert_eq!(list["total"], 1, "{list}");
    let alert = &list["items"][0];
    assert_eq!(alert["event"], "isp_payment_due");
    assert!(addresses(&app).is_empty());
    let mut customer = app.customer_of("c@example.com", &[acme.project]).await;
    assert_eq!(mine(&mut customer).await["total"], 0);

    let dues = admin.get("/api/isp-dues?days=0").await.expect(200);
    let periods: Vec<Value> = dues["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|due| {
            json!({
                "charge_id": due["charge_id"], "period_start": due["period_start"],
                "period_end": due["period_end"],
            })
        })
        .collect();
    let waiver = json!({ "reason": "Free", "periods": periods });
    admin.post("/api/isp-dues/waive", waiver).await.expect(204);
    run(&app).await;
    let closed = &mine(&mut admin).await["items"][0];
    assert!(closed["closed_at"].is_string());
}
