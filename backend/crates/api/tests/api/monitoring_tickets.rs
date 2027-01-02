//! The open ticket of each link in live monitoring, and boosting a ticket.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_live_link, add_location, add_project, id_of, ticket_details,
};

/// Raises a ticket about a link.
async fn raise(client: &mut TestClient, link: Uuid, subject: &str) -> Uuid {
    let mut body = ticket_details(client, "Link down", subject).await;
    body["link_id"] = json!(link);
    id_of(&client.post("/api/tickets", body).await.expect(201))
}

/// The ticket that live monitoring shows next to the only link.
async fn shown_ticket(client: &mut TestClient) -> Value {
    let links = client.get("/api/monitoring/links").await.expect(200);
    assert_eq!(links["total"], 1, "{links}");
    links["items"][0]["ticket"].clone()
}

/// The first active priority, which a boost gives.
async fn top_priority(client: &mut TestClient) -> Value {
    let options = client.get("/api/ticket-options").await.expect(200);
    let mut priorities: Vec<Value> = options["priorities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|priority| priority["is_active"] == true)
        .cloned()
        .collect();
    priorities.sort_by_key(|priority| priority["position"].as_i64().unwrap());
    priorities[0].clone()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn live_monitoring_shows_the_open_ticket_of_a_link(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_live_link(&mut admin, location).await;
    assert!(shown_ticket(&mut admin).await.is_null());

    let first = raise(&mut admin, link, "Slow since the morning").await;
    let ticket = shown_ticket(&mut admin).await;
    assert_eq!(id_of(&ticket), first);
    assert_eq!(ticket["subject"], "Slow since the morning");
    assert!(ticket["status_name"].is_string());
    assert!(ticket["priority_name"].is_string());
    assert_eq!(ticket["other_count"], 0);

    // The newest open one shows, and counts the others.
    let second = raise(&mut admin, link, "Down again").await;
    let ticket = shown_ticket(&mut admin).await;
    assert_eq!(id_of(&ticket), second);
    assert_eq!(ticket["other_count"], 1);

    // Without tickets.view the column stays empty.
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["monitoring.view"])
        .await;
    assert!(shown_ticket(&mut viewer).await.is_null());

    // Customers never see tickets here, even their own project's.
    let mut owner = app.customer_of("owner@example.com", &[project]).await;
    assert!(shown_ticket(&mut owner).await.is_null());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_boost_gives_the_top_priority_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_live_link(&mut admin, location).await;
    let id = raise(&mut admin, link, "Down").await;
    let top = top_priority(&mut admin).await;
    let path = format!("/api/tickets/{id}/boost");

    // Someone who may only look cannot boost.
    let mut reader = app
        .signed_in_with("reader@example.com", &["tickets.view"])
        .await;
    reader.post(&path, json!({})).await.expect(403);

    let boosted = admin.post(&path, json!({})).await.expect(200);
    assert_eq!(boosted["priority_id"], top["id"]);
    assert_eq!(shown_ticket(&mut admin).await["priority_id"], top["id"]);
    // A second boost changes nothing and is no error.
    let again = admin.post(&path, json!({})).await.expect(200);
    assert_eq!(again["priority_id"], top["id"]);
    assert_eq!(again["updated_at"], boosted["updated_at"]);

    // The change shows in the timeline like any other.
    let timeline = admin
        .get(&format!("/api/tickets/{id}/timeline"))
        .await
        .expect(200);
    assert!(
        timeline.to_string().contains(top["name"].as_str().unwrap()),
        "{timeline}"
    );

    // Customers cannot boost.
    let mut owner = app.customer_of("owner@example.com", &[project]).await;
    let status = owner.post(&path, json!({})).await.status;
    assert!(status == 403 || status == 404, "{status}");
}
