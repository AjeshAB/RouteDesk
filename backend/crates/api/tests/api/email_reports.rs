//! Reports that go out by email.

use integrations::mail::MailError;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    TestApp, TestClient, add_billed_project, add_example_charges, add_seller, add_ticket, id_of,
    isp_dues, linked_costs, pay_isp, run_billing,
};

const REPORTS: &str = "/api/email-reports";

/// Does what the timer does.
async fn run(app: &TestApp) {
    services::email_reports::run_email_reports(&app.ctx)
        .await
        .unwrap();
    services::email_reports::send_report_emails(&app.ctx)
        .await
        .unwrap();
}

/// A report that is on and goes out every day at midnight.
fn report(kind: &str) -> Value {
    json!({
        "name": format!("Test {kind}"), "kind": kind, "is_on": true, "team_id": null,
        "schedule": { "frequency": "daily", "weekdays": [1, 2, 3, 4, 5, 6, 7], "month_day": 1,
                      "at": "00:00:00" },
        "recipients": { "emails": ["boss@example.com"] },
        "days_ahead": 7, "skips_empty": true,
    })
}

/// Lets a day pass for every report.
async fn next_day(app: &TestApp) {
    sqlx::query("UPDATE email_reports SET handled_until = handled_until - interval '1 day'")
        .execute(&app.pool)
        .await
        .unwrap();
}

async fn preview(client: &mut TestClient, kind: &str) -> Value {
    let path = format!("{REPORTS}/preview");
    client.post(&path, report(kind)).await.expect(200)
}

fn has(text: &Value, part: &str) -> bool {
    text.as_str().unwrap().contains(part)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn starts_with_reports_that_are_off(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let list = admin.get(REPORTS).await.expect(200);
    let reports = list["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 8, "{list}");
    for report in reports {
        assert_eq!(report["is_on"], false);
        assert!(report["next_at"].is_null());
        let roles = report["recipients"]["role_ids"].as_array().unwrap();
        assert!(!roles.is_empty(), "{report}");
        // Each can be switched on as it is.
        let mut input = report.clone();
        input["is_on"] = json!(true);
        let path = format!("{REPORTS}/{}", id_of(report));
        admin.put(&path, input).await.expect(200);
    }
    let network = reports
        .iter()
        .find(|report| report["name"] == "Network tickets")
        .unwrap();
    assert_eq!(network["team_name"], "Network");
    next_day(&app).await;
    run(&app).await;
    assert!(app.mailer.sent().is_empty(), "there is nothing to report");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn goes_out_once_to_everyone_on_the_list(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    add_ticket(&mut admin, "General request", "Acme <b>").await;
    let lead = app.role_id("Network lead").await;
    let user = app.add_user("lead@example.com", lead).await;

    let mut input = report("team_tickets");
    input["recipients"] = json!({
        "role_ids": [lead], "user_ids": [user], "emails": ["LEAD@example.com", "boss@example.com"]
    });
    let created = admin.post(REPORTS, input).await.expect(201);
    run(&app).await;
    assert!(
        app.mailer.sent().is_empty(),
        "this morning is not made up for"
    );

    next_day(&app).await;
    run(&app).await;
    run(&app).await;
    let sent = app.mailer.sent();
    let mut readers: Vec<_> = sent.iter().map(|email| email.to.as_str()).collect();
    readers.sort_unstable();
    assert_eq!(readers, ["boss@example.com", "lead@example.com"]);
    assert_eq!(sent[0].subject, "Tickets of all teams: 1 not done, 0 late");
    assert!(sent[0].is_automatic);
    assert!(sent[0].body.contains("Acme <b>"));
    let html = sent[0].html.as_deref().unwrap();
    assert!(html.contains("Acme &lt;b&gt;") && !html.contains("Acme <b>"));
    assert!(html.contains("http://app.test/operations/tickets/"));

    let list = admin.get(REPORTS).await.expect(200);
    let reports = list["reports"].as_array().unwrap();
    let report = reports
        .iter()
        .find(|report| report["id"] == created["id"])
        .unwrap();
    assert_eq!(report["last_run"]["sent"], 2);
    assert!(report["next_at"].as_str().unwrap().ends_with("T00:00:00"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tries_again_and_says_what_went_wrong(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut input = report("missing_isp_bills");
    input["skips_empty"] = json!(false);
    let created = admin.post(REPORTS, input).await.expect(201);
    app.mailer
        .refuse(Some(MailError::for_now("The server is full")));
    next_day(&app).await;
    run(&app).await;
    let list = admin.get(REPORTS).await.expect(200);
    let reports = list["reports"].as_array().unwrap();
    let report = reports
        .iter()
        .find(|report| report["id"] == created["id"])
        .unwrap();
    assert_eq!(report["last_run"]["waiting"], 1);
    assert_eq!(report["last_run"]["problem"], "The server is full");
    let log = admin.get("/api/mail-logs?kind=report").await.expect(200);
    assert_eq!(log["items"][0]["status"], "queued");
    assert_eq!(log["items"][0]["problem"], "The server is full");

    app.mailer.refuse(None);
    run(&app).await;
    assert!(app.mailer.sent().is_empty(), "too early to try again");
    sqlx::query("UPDATE email_report_emails SET next_try_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    run(&app).await;
    assert_eq!(app.mailer.sent().len(), 1);
    let log = admin.get("/api/mail-logs?kind=report").await.expect(200);
    assert_eq!(log["items"][0]["status"], "sent");
    assert_eq!(log["items"][0]["tries"], 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn shows_payments_and_invoices(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = linked_costs(&pool, &mut admin, 5).await;
    let due = preview(&mut admin, "isp_payments_due").await;
    assert!(has(&due["subject"], "2 late, 0 coming"), "{due}");
    // Two costs of ₹1,000 with 18% tax.
    assert!(has(&due["html"], "₹2,360.00"));
    assert!(has(
        &due["html"],
        &format!("/operations/links/{}", acme.link)
    ));

    let list = isp_dues(&mut admin, "days=0").await;
    let dues: Vec<&Value> = list["items"].as_array().unwrap().iter().collect();
    pay_isp(&mut admin, &dues).await;
    let bills = preview(&mut admin, "missing_isp_bills").await;
    assert_eq!(bills["subject"], "Missing ISP invoices: 1");
    assert!(has(&bills["html"], "UTR-77"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn lists_invoices_that_are_late(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_seller(&mut admin).await;
    let rules = json!({ "is_auto_issue": true });
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", rules).await;
    add_example_charges(&mut admin, acme.link).await;
    assert_eq!(run_billing(&mut admin, acme.project).await.len(), 1);
    sqlx::query("UPDATE invoices SET due_on = CURRENT_DATE - 10")
        .execute(&pool)
        .await
        .unwrap();
    let late = preview(&mut admin, "unpaid_invoices").await;
    assert!(has(&late["subject"], "Overdue customer invoices on "));
    assert!(late["subject"].as_str().unwrap().ends_with(": 1"), "{late}");
    assert!(has(&late["html"], "Left to pay"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_for_people_who_may_see_what_is_in_it(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let created = admin
        .post(REPORTS, report("isp_payments_due"))
        .await
        .expect(201);
    let path = format!("{REPORTS}/{}", id_of(&created));

    let mut noc = app
        .signed_in_with(
            "noc@example.com",
            &["alerts.view", "alerts.edit", "ticket_reports.view"],
        )
        .await;
    let list = noc.get(REPORTS).await.expect(200);
    let allowed: Vec<_> = list["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|kind| kind["is_allowed"].as_bool().unwrap())
        .collect();
    assert_eq!(allowed, [true, true, false, false, false]);
    noc.post(REPORTS, report("ticket_activity"))
        .await
        .expect(201);
    for action in ["", "/preview", "/send-to-me"] {
        noc.post(&format!("{REPORTS}{action}"), report("isp_payments_due"))
            .await
            .expect(403);
    }
    // Turning it into something else would take it away from others.
    noc.put(&path, report("team_tickets")).await.expect(403);
    noc.delete(&path).await.expect(403);

    let mut reader = app
        .signed_in_with("reader@example.com", &["alerts.view", "isp_payments.view"])
        .await;
    reader.get(REPORTS).await.expect(200);
    reader
        .put(&path, report("isp_payments_due"))
        .await
        .expect(403);
    let mut stranger = app
        .signed_in_with("stranger@example.com", &["isp_payments.view"])
        .await;
    stranger.get(REPORTS).await.expect(403);
    let mut customer = app.customer_of("anu@acme.example", &[]).await;
    customer.get(REPORTS).await.expect(403);

    admin.delete(&path).await.expect(204);
    admin.delete(&path).await.expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn checks_the_input_and_sends_a_trial(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut input = report("ticket_activity");
    input["recipients"] = json!({});
    let refused = admin.post(REPORTS, input.clone()).await.expect(422);
    assert!(refused["fields"]["recipients"].is_string());
    input["is_on"] = json!(false);
    admin.post(REPORTS, input.clone()).await.expect(201);
    let taken = admin.post(REPORTS, input.clone()).await.expect(422);
    assert!(taken["fields"]["name"].is_string());

    let path = format!("{REPORTS}/send-to-me");
    let sent = admin.post(&path, input).await.expect(200);
    assert_eq!(sent["address"], "admin@example.com");
    let emails = app.mailer.sent();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].subject.starts_with("Ticket activity on "));
}
