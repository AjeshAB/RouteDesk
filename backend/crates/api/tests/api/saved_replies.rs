//! Ready-made answers, and filling them in.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    TestApp, add_link, add_location, add_project, add_ticket, id_of, ticket_details,
};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_saved_reply_is_filled_in_for_a_ticket(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let reply =
        json!({ "name": "Hello", "body": "We look at {location}.\nProject: {project}\n{me}" });
    let created = admin.post("/api/saved-replies", reply.clone()).await;
    let id = id_of(&created.expect(201));
    admin.post("/api/saved-replies", reply).await.expect(422);
    let unknown = json!({ "name": "Other", "body": "{password}" });
    admin.post("/api/saved-replies", unknown).await.expect(422);

    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let mut details = ticket_details(&mut admin, "Link down", "No internet").await;
    details["link_id"] = json!(link);
    let ticket = id_of(&admin.post("/api/tickets", details).await.expect(201));
    let plain = add_ticket(&mut admin, "General request", "Hello").await;

    let mut text_for = async |ticket: uuid::Uuid| -> String {
        let path = format!("/api/tickets/{ticket}/saved-replies");
        let list = admin.get(&path).await.expect(200);
        let list = list.as_array().unwrap().clone();
        let found = list.iter().find(|item| item["id"] == json!(id)).unwrap();
        found["body"].as_str().unwrap().to_owned()
    };
    assert!(
        text_for(ticket)
            .await
            .starts_with("We look at Kochi.\nProject: Acme\n")
    );
    // Lines about what the ticket does not have are left out.
    assert!(!text_for(plain).await.contains("Project"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_reply_that_a_rule_sends_stays(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let reply = json!({ "name": "Thanks", "body": "Thank you for writing." });
    let id = id_of(&admin.post("/api/saved-replies", reply).await.expect(201));
    let rule = json!({
        "name": "Say thanks", "is_active": true, "trigger": "created",
        "actions": [{ "kind": "reply", "saved_reply_id": id }],
    });
    let rule = id_of(&admin.post("/api/ticket-rules", rule).await.expect(201));
    let path = format!("/api/saved-replies/{id}");
    admin.delete(&path).await.expect(409);
    let rule = format!("/api/ticket-rules/{rule}");
    admin.delete(&rule).await.expect(204);
    admin.delete(&path).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn saved_replies_need_their_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let body = json!({ "name": "Hello", "body": "Hello" });
    let mut agent = app
        .signed_in_with("agent@example.com", &["tickets.view", "tickets.edit"])
        .await;
    agent.get("/api/saved-replies").await.expect(200);
    agent
        .post("/api/saved-replies", body.clone())
        .await
        .expect(403);
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["tickets.view"])
        .await;
    viewer.get("/api/saved-replies").await.expect(403);
    let mut customer = app.customer_of("c@example.com", &[]).await;
    customer.get("/api/saved-replies").await.expect(403);
    app.visitor().get("/api/saved-replies").await.expect(401);
}
