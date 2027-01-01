//! Tickets in the customer portal: what customers see, raise and answer.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_link, add_location, add_project, add_ticket, condition, id_of, search,
    status_change, ticket_details,
};

/// Finds a type that customers can raise.
async fn customer_type(client: &mut TestClient, name: &str) -> Value {
    let types = client.get("/api/customer-ticket-types").await.expect(200);
    let mut types = types.as_array().unwrap().iter();
    types.find(|item| item["name"] == name).unwrap()["id"].clone()
}

/// Raises a ticket as a customer.
async fn raise(client: &mut TestClient, project: Uuid, subject: &str) -> Uuid {
    let type_id = customer_type(client, "General request").await;
    let body = json!({ "type_id": type_id, "subject": subject, "project_id": project });
    id_of(&client.post("/api/customer-tickets", body).await.expect(201))
}

async fn reply(client: &mut TestClient, ticket: Uuid, body: &str, status: u16) -> Value {
    let path = format!("/api/customer-tickets/{ticket}/replies");
    client
        .post(&path, json!({ "body": body }))
        .await
        .expect(status)
}

/// Closes an open ticket as staff.
async fn close(client: &mut TestClient, ticket: Uuid, from: &str) {
    let change = status_change(client, from, "Closed").await;
    let path = format!("/api/tickets/{ticket}/status");
    client.post(&path, change).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_and_staff_answer_each_other(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;

    let type_id = customer_type(&mut customer, "Link down").await;
    let mut body = json!({ "type_id": type_id, "subject": "No internet", "link_id": link,
                           "details": { "contact_name": "Anu" } });
    let ticket = customer.post("/api/customer-tickets", body.clone()).await;
    let ticket = ticket.expect(201);
    let id = id_of(&ticket);
    assert_eq!(ticket["location_name"], "Kochi");
    assert_eq!(ticket["is_answered"], false);
    for key in [
        "team_name",
        "priority_name",
        "assignees",
        "tags",
        "created_by_name",
    ] {
        assert!(ticket.get(key).is_none(), "{key}");
    }
    // What only staff know, or only know later, is not asked.
    for key in ["cause", "isp_complaint_number"] {
        body["details"] = json!({ key: "x" });
        let path = "/api/customer-tickets";
        customer.post(path, body.clone()).await.expect(422);
    }

    let waiting = json!({ "conditions": [condition("awaits_reply", "is_yes", &[])] });
    let found = search(&mut admin, waiting.clone()).await;
    assert_eq!(found["total"], 1);
    assert_eq!(found["items"][0]["team_name"], "Network Warriors");

    let entries = format!("/api/tickets/{id}/entries");
    let note = json!({ "body": "They never pay on time" });
    admin.post(&entries, note).await.expect(201);
    assert_eq!(search(&mut admin, waiting.clone()).await["total"], 1);
    let answer = json!({ "body": "We are on it", "is_public": true });
    admin.post(&entries, answer).await.expect(201);
    assert_eq!(search(&mut admin, waiting.clone()).await["total"], 0);

    reply(&mut customer, id, " ", 422).await;
    assert_eq!(
        reply(&mut customer, id, "Thank you", 201).await["is_answered"],
        false
    );
    assert_eq!(search(&mut admin, waiting).await["total"], 1);
    let path = format!("/api/customer-tickets/{id}/replies");
    let replies = customer.get(&path).await.expect(200);
    let seen: Vec<_> = replies
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (item["body"].as_str().unwrap(), item["author_name"].as_str()))
        .collect();
    assert_eq!(
        seen,
        [("We are on it", None), ("Thank you", Some("Test Person"))]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_only_see_what_is_for_them(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let other = add_project(&mut admin, "Other").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let mut stranger = app.customer_of("o@example.com", &[other]).await;

    let mut body = ticket_details(&mut admin, "Link down", "Hidden").await;
    body["project_id"] = json!(project);
    body["details"] = json!({ "isp_complaint_number": "42", "contact_name": "Anu" });
    let id = id_of(&admin.post("/api/tickets", body.clone()).await.expect(201));
    let path = format!("/api/customer-tickets/{id}");
    customer.get(&path).await.expect(404);
    reply(&mut customer, id, "Hello", 404).await;
    let public = json!({ "body": "Hello", "is_public": true });
    let entries = format!("/api/tickets/{id}/entries");
    admin.post(&entries, public.clone()).await.expect(409);

    body["is_for_customer"] = json!(true);
    let staff_path = format!("/api/tickets/{id}");
    admin.put(&staff_path, body.clone()).await.expect(200);
    let seen = customer.get(&path).await.expect(200);
    assert_eq!(seen["details"], json!({ "contact_name": "Anu" }));
    let list = customer.get("/api/customer-tickets?group=open").await;
    assert_eq!(list.expect(200)["total"], 1);
    let list = customer.get("/api/customer-tickets?group=resolved").await;
    assert_eq!(list.expect(200)["total"], 0);
    stranger.get(&path).await.expect(404);
    stranger.get(&format!("{path}/replies")).await.expect(404);
    reply(&mut stranger, id, "Hello", 404).await;
    let list = stranger.get("/api/customer-tickets").await.expect(200);
    assert_eq!(list["total"], 0);

    // With another customer, the old messages stay behind.
    admin.post(&entries, public).await.expect(201);
    body["project_id"] = json!(other);
    admin.put(&staff_path, body).await.expect(200);
    customer.get(&path).await.expect(404);
    let replies = stranger.get(&format!("{path}/replies")).await.expect(200);
    assert_eq!(replies, json!([]));

    // Nobody raises a ticket for somebody else's project.
    let type_id = customer_type(&mut customer, "General request").await;
    let mut body = json!({ "type_id": type_id, "subject": "Hi", "project_id": other });
    let path = "/api/customer-tickets";
    customer.post(path, body.clone()).await.expect(404);
    body["project_id"] = Value::Null;
    customer.post(path, body).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_reply_opens_a_closed_ticket_for_some_days(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let id = raise(&mut customer, project, "New address").await;
    close(&mut admin, id, "Open").await;

    let path = format!("/api/customer-tickets/{id}");
    let closed = customer.get(&path).await.expect(200);
    assert!(closed["can_reply_until"].is_string());
    let opened = reply(&mut customer, id, "Not done yet", 201).await;
    assert_eq!(opened["status_group"], "open");
    let staff = admin.get(&format!("/api/tickets/{id}")).await.expect(200);
    assert_eq!(staff["status_name"], "Reopened");
    assert_eq!(staff["awaits_reply"], true);

    close(&mut admin, id, "Reopened").await;
    sqlx::query("UPDATE tickets SET resolved_at = now() - interval '8 days'")
        .execute(&pool)
        .await
        .unwrap();
    reply(&mut customer, id, "Once more", 409).await;
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn merging_keeps_customers_apart(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let first = raise(&mut customer, project, "No internet").await;
    let second = raise(&mut customer, project, "Still no internet").await;
    let hidden = add_ticket(&mut admin, "Link down", "Internal").await;
    reply(&mut customer, second, "Please hurry", 201).await;

    let path = format!("/api/tickets/{second}/merge");
    let body = json!({ "into_id": hidden });
    admin.post(&path, body).await.expect(409);
    let body = json!({ "into_id": first });
    admin.post(&path, body).await.expect(200);
    let seen = customer
        .get(&format!("/api/customer-tickets/{second}"))
        .await;
    assert_eq!(seen.expect(200)["merged_into_id"], json!(first));
    reply(&mut customer, second, "Hello?", 409).await;
    let path = format!("/api/customer-tickets/{first}/replies");
    let replies = customer.get(&path).await.expect(200);
    assert_eq!(replies.as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_add_files_but_do_not_change_them(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let id = raise(&mut customer, project, "No internet").await;
    let upload = |name: &str, audience: &str| {
        format!("/api/files?owner_kind=ticket&owner_id={id}&name={name}&audience={audience}")
    };
    let content = b"Notes".to_vec();
    let path = upload("internal.txt", "staff");
    admin.post_file(&path, content.clone()).await.expect(201);
    let path = upload("speed.txt", "staff");
    let file = customer.post_file(&path, content).await.expect(201);
    assert_eq!(file["audience"], "customer");

    let path = format!("/api/files?owner_kind=ticket&owner_id={id}");
    let files = customer.get(&path).await.expect(200);
    assert_eq!(files.as_array().unwrap().len(), 1);
    let path = format!("/api/files/{}", id_of(&file));
    customer.delete(&path).await.expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customer_tickets_need_their_permissions(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let id = raise(&mut customer, project, "No internet").await;
    let type_id = customer_type(&mut customer, "General request").await;
    let body = json!({ "type_id": type_id, "subject": "Hi", "project_id": project });

    // Staff have their own endpoints, and these would hide things from them.
    admin.get("/api/customer-tickets").await.expect(403);
    let path = "/api/customer-tickets";
    admin.post(path, body.clone()).await.expect(403);
    // A role can switch raising and answering off.
    sqlx::query("DELETE FROM role_permissions WHERE permission = 'tickets.create'")
        .execute(&pool)
        .await
        .unwrap();
    customer.get(path).await.expect(200);
    customer.post(path, body).await.expect(403);
    reply(&mut customer, id, "Hello", 403).await;
    customer.get("/api/customer-ticket-types").await.expect(403);
}
