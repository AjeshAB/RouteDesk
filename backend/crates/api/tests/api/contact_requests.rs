//! The contact form of the public website.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{TestApp, TestClient, search};

const PATH: &str = "/api/contact-requests";

/// A message as a visitor fills it in.
fn message(email: &str) -> Value {
    json!({
        "name": "Priya Nair",
        "company": "Example Retail",
        "email": email,
        "phone": "+91 90000 00000",
        "site_count": "up_to_50",
        "message": "We look after 30 branches.",
    })
}

async fn all_tickets(admin: &mut TestClient) -> Vec<Value> {
    let query = json!({ "sort": { "field": "created_at", "is_descending": true } });
    let found = search(admin, query).await;
    found["items"].as_array().unwrap().clone()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_message_becomes_a_ticket_for_sales(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    app.visitor()
        .post(PATH, message("Priya@Example.com"))
        .await
        .expect(204);

    let tickets = all_tickets(&mut admin).await;
    assert_eq!(tickets.len(), 1);
    let ticket = &tickets[0];
    assert_eq!(ticket["subject"], "Website enquiry from Example Retail");
    assert_eq!(ticket["type_name"], "General request");
    assert_eq!(ticket["team_name"], "Sales");
    assert_eq!(ticket["sender"], "Priya Nair <priya@example.com>");
    assert_eq!(ticket["awaits_reply"], true);
    assert_eq!(ticket["email_addresses"], json!(["priya@example.com"]));
    let description = ticket["description"].as_str().unwrap();
    assert!(description.starts_with("We look after 30 branches."));
    assert!(description.contains("Sites: 11 to 50"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn mistakes_are_shown_beside_the_fields(pool: PgPool) {
    let app = TestApp::new(pool);
    let wrong = json!({ "name": " ", "email": "priya", "message": "" });
    let answer = app.visitor().post(PATH, wrong).await.expect(422);
    for field in ["name", "email", "message"] {
        assert!(answer["fields"][field].is_string(), "{field}");
    }
    let mut admin = app.admin().await;
    assert!(all_tickets(&mut admin).await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_program_that_fills_the_hidden_field_raises_nothing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut body = message("bot@example.com");
    body["website"] = json!("https://spam.example.com");
    // The same answer as for a person, so the program learns nothing.
    app.visitor().post(PATH, body).await.expect(204);
    let mut admin = app.admin().await;
    assert!(all_tickets(&mut admin).await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn one_address_can_only_write_a_few_times_an_hour(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut visitor = app.visitor();
    for _ in 0..3 {
        visitor
            .post(PATH, message("priya@example.com"))
            .await
            .expect(204);
    }
    let refused = visitor
        .post(PATH, message("PRIYA@example.com"))
        .await
        .expect(409);
    assert!(refused["message"].as_str().unwrap().contains("last hour"));
    // Somebody else still gets through.
    visitor
        .post(PATH, message("anu@example.com"))
        .await
        .expect(204);
    let mut admin = app.admin().await;
    assert_eq!(all_tickets(&mut admin).await.len(), 4);
}
