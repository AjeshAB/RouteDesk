//! Tickets for payments to ISPs that fall due.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_cost, id_of, isp_dues, linked_costs, pay_isp, status_change,
};

async fn run(app: &TestApp) {
    services::tickets::run_ticket_timer(&app.ctx).await.unwrap();
}

/// The tickets about a link, newest first.
async fn tickets(client: &mut TestClient, link: Uuid) -> Vec<Value> {
    let body = json!({ "query": {}, "place": { "link_id": link } });
    let found = client.post("/api/tickets/search", body).await.expect(200);
    let items = found["items"].as_array().unwrap().iter();
    items
        .filter(|ticket| ticket["type_name"] == "Recurring payment")
        .cloned()
        .collect()
}

async fn notes(client: &mut TestClient, ticket: &Value) -> Vec<String> {
    let path = format!("/api/tickets/{}/timeline", id_of(ticket));
    let timeline = client.get(&path).await.expect(200);
    let items = timeline["items"].as_array().unwrap().iter();
    items
        .filter_map(|item| item["entry"]["body"].as_str())
        .map(str::to_owned)
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_gets_one_ticket_until_its_isp_is_paid(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = linked_costs(&pool, &mut admin, 0).await;
    run(&app).await;
    run(&app).await;
    let found = tickets(&mut admin, acme.link).await;
    assert_eq!(found.len(), 1, "two costs of a link share a ticket");
    let ticket = admin
        .get(&format!("/api/tickets/{}", id_of(&found[0])))
        .await
        .expect(200);
    assert_eq!(ticket["team_name"], "Network");
    assert_eq!(ticket["is_for_customer"], false);
    assert!(ticket["subject"].as_str().unwrap().contains("Jio at "));
    let text = ticket["description"].as_str().unwrap();
    assert!(text.contains("Internet plan") && text.contains("Static IP"));
    // Whoever reads tickets may not know what we pay.
    assert!(!text.contains("1000") && !text.contains("1,000"));

    // A cost that is added later goes into the same ticket.
    add_cost(&mut admin, acme.link, "Installation", 0).await;
    run(&app).await;
    assert_eq!(tickets(&mut admin, acme.link).await.len(), 1);
    let told = notes(&mut admin, &ticket).await;
    assert!(told[0].starts_with("Another payment falls due"), "{told:?}");

    let list = isp_dues(&mut admin, "days=7").await;
    let dues: Vec<&Value> = list["items"].as_array().unwrap().iter().collect();
    assert_eq!(dues.len(), 3);
    pay_isp(&mut admin, &dues[..2]).await;
    run(&app).await;
    assert_eq!(
        tickets(&mut admin, acme.link).await[0]["status_group"],
        "open"
    );
    let last = pay_isp(&mut admin, &dues[2..]).await;
    run(&app).await;
    assert_eq!(
        tickets(&mut admin, acme.link).await[0]["status_group"],
        "resolved"
    );

    // The payment did not count after all.
    let path = format!("/api/isp-payments/{}/reject", id_of(&last));
    let reason = json!({ "reason": "The bank sent it back" });
    admin.post(&path, reason).await.expect(200);
    run(&app).await;
    assert_eq!(tickets(&mut admin, acme.link).await.len(), 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn old_dues_and_closed_tickets_bring_no_tickets(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    // Due 20 days ago, before tickets were switched on, and again in 10 days or so.
    let acme = linked_costs(&pool, &mut admin, 20).await;
    run(&app).await;
    assert!(tickets(&mut admin, acme.link).await.is_empty());

    let mut settings = admin.get("/api/ticket-options").await.expect(200)["settings"].clone();
    settings["payment_days"] = json!(30);
    admin
        .put("/api/ticket-settings", settings.clone())
        .await
        .expect(200);
    run(&app).await;
    let found = tickets(&mut admin, acme.link).await;
    assert_eq!(found.len(), 1);

    // A smaller setting does not make them look paid.
    settings["payment_days"] = json!(0);
    admin
        .put("/api/ticket-settings", settings.clone())
        .await
        .expect(200);
    run(&app).await;
    assert_eq!(
        tickets(&mut admin, acme.link).await[0]["status_group"],
        "open"
    );

    // Somebody closes it without paying. It does not come back.
    let change = status_change(&mut admin, "Open", "Closed").await;
    let path = format!("/api/tickets/{}/status", id_of(&found[0]));
    admin.post(&path, change).await.expect(200);
    run(&app).await;
    assert_eq!(tickets(&mut admin, acme.link).await.len(), 1);

    settings["payment_days"] = json!(61);
    admin
        .put("/api/ticket-settings", settings)
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn can_be_switched_off(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = linked_costs(&pool, &mut admin, 0).await;
    let mut settings = admin.get("/api/ticket-options").await.expect(200)["settings"].clone();
    settings["payment_type_id"] = Value::Null;
    admin
        .put("/api/ticket-settings", settings)
        .await
        .expect(200);
    run(&app).await;
    assert!(tickets(&mut admin, acme.link).await.is_empty());
}
