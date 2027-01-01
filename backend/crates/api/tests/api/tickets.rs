//! Tickets: raising, moving, assigning, and their timeline.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_link, add_location, add_project, add_ticket, condition, id_of, join,
    search, status_change, ticket_details, ticket_option,
};

/// What staff who work on tickets have.
const EMPLOYEE: [&str; 3] = ["tickets.view", "tickets.create", "tickets.edit"];
/// What leads have on top.
const LEAD: [&str; 4] = [
    "tickets.view",
    "tickets.create",
    "tickets.edit",
    "tickets.assign",
];

async fn assign(client: &mut TestClient, ticket: Uuid, users: &[Uuid], status: u16) -> Value {
    let path = format!("/api/tickets/{ticket}/assignees");
    let body = json!({ "user_ids": users });
    client.put(&path, body).await.expect(status)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_ticket_takes_its_place_from_the_link(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let other = add_project(&mut admin, "Other").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;

    let mut body = ticket_details(&mut admin, "Link down", " No signal ").await;
    body["link_id"] = json!(link);
    body["project_id"] = json!(other);
    let ticket = admin.post("/api/tickets", body).await.expect(201);
    assert_eq!(ticket["code"], "TKT-1001");
    assert_eq!(ticket["subject"], "No signal");
    assert_eq!(ticket["status_name"], "Open");
    assert_eq!(ticket["team_name"], "Network Warriors");
    assert_eq!(ticket["location_name"], "Kochi");
    assert_eq!(ticket["project_name"], "Acme");

    let found = search(&mut admin, json!({ "search": "acme" })).await;
    assert_eq!(found["total"], 1);
    for path in [
        format!("/api/links/{link}"),
        format!("/api/locations/{location}"),
    ] {
        admin.delete(&path).await.expect(409);
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn statuses_insist_on_notes_and_details(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_ticket(&mut admin, "Link down", "No signal").await;
    let path = format!("/api/tickets/{id}/status");

    let mut pause = status_change(&mut admin, "Open", "Postponed").await;
    let error = admin.post(&path, pause.clone()).await.expect(422);
    assert!(error["fields"]["note"].is_string());
    pause["note"] = json!("Site is closed until Monday");
    let paused = admin.post(&path, pause.clone()).await.expect(200);
    assert_eq!(paused["status_group"], "paused");
    // The page of a second person still shows the old status.
    admin.post(&path, pause).await.expect(409);

    let mut close = status_change(&mut admin, "Postponed", "Closed").await;
    let error = admin.post(&path, close.clone()).await.expect(422);
    assert!(error["fields"]["cause"].is_string());
    close["details"] = json!({ "cause": "Fibre cut" });
    let closed = admin.post(&path, close).await.expect(200);
    assert!(closed["resolved_at"].is_string());
    assert_eq!(closed["details"]["cause"], "Fibre cut");

    // The cause stays as long as the ticket is closed.
    let body = ticket_details(&mut admin, "Link down", "No signal").await;
    let ticket_path = format!("/api/tickets/{id}");
    admin.put(&ticket_path, body).await.expect(422);
    let reopen = status_change(&mut admin, "Closed", "Reopened").await;
    let reopened = admin.post(&path, reopen).await.expect(200);
    assert!(reopened["resolved_at"].is_null());

    // Other types do not ask for a cause.
    let request = add_ticket(&mut admin, "General request", "New router").await;
    let close = status_change(&mut admin, "Open", "Closed").await;
    let path = format!("/api/tickets/{request}/status");
    admin.post(&path, close).await.expect(200);
    let done = condition("status_group", "is_any_of", &["resolved"]);
    let open = search(&mut admin, json!({ "conditions": [done] })).await;
    assert_eq!(open["total"], 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_timeline_shows_notes_and_changes(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut author = app.signed_in_with("a@example.com", &EMPLOYEE).await;
    let mut colleague = app.signed_in_with("b@example.com", &EMPLOYEE).await;
    let id = add_ticket(&mut author, "Link down", "No signal").await;
    let call = ticket_option(&mut author, "entry_types", "Called the ISP").await;
    let entries = format!("/api/tickets/{id}/entries");
    let body =
        json!({ "type_id": call["id"], "body": "They send an enginer", "duration_minutes": 12 });
    let entry = id_of(&author.post(&entries, body.clone()).await.expect(201));
    author
        .post(&entries, json!({ "body": " " }))
        .await
        .expect(422);

    let entry_path = format!("/api/ticket-entries/{entry}");
    colleague.put(&entry_path, body.clone()).await.expect(403);
    let mut corrected = body;
    corrected["body"] = json!("They send an engineer");
    author.put(&entry_path, corrected).await.expect(200);

    let path = format!("/api/tickets/{id}/timeline");
    let timeline = colleague.get(&path).await.expect(200);
    assert_eq!(timeline["total"], 3);
    let items = timeline["items"].as_array().unwrap();
    let change = &items[0]["change"]["changes"]["Corrected entry: text"];
    assert_eq!(change["from"], "They send an enginer");
    assert_eq!(items[1]["entry"]["type_name"], "Called the ISP");
    assert_eq!(items[1]["entry"]["body"], "They send an engineer");
    assert!(items[1]["entry"]["edited_at"].is_string());
    assert_eq!(items[2]["change"]["action"], "created");
    assert_eq!(items[2]["change"]["changes"]["type"]["to"], "Link down");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn leads_assign_and_employees_take_free_tickets(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut lead = app.signed_in_with("lead@example.com", &LEAD).await;
    let mut other_lead = app.signed_in_with("other@example.com", &LEAD).await;
    let mut employee = app.signed_in_with("e@example.com", &EMPLOYEE).await;
    // The form of a ticket offers the teams, also to people who cannot see them elsewhere.
    employee.get("/api/teams").await.expect(200);
    let id = add_ticket(&mut lead, "Link down", "No signal").await;
    let ticket = lead.get(&format!("/api/tickets/{id}")).await.expect(200);
    let sales = ticket_option(&mut lead, "types", "General request").await;
    join(&app, &ticket["team_id"], "lead@example.com", "lead").await;
    let worker = join(&app, &ticket["team_id"], "e@example.com", "employee").await;
    let outsider = join(&app, &sales["default_team_id"], "other@example.com", "lead").await;

    // Another team's lead cannot decide, and nobody gets someone from outside.
    assign(&mut other_lead, id, &[worker], 403).await;
    assign(&mut lead, id, &[outsider], 422).await;
    let taken = assign(&mut employee, id, &[worker], 200).await;
    assert_eq!(taken["assignees"][0]["id"], json!(worker));
    let path = format!("/api/tickets/{id}/candidates");
    let candidates = lead.get(&path).await.expect(200);
    assert_eq!(candidates.as_array().unwrap().len(), 2);
    let mine = condition("assignees", "is_any_of", &["me"]);
    let found = search(&mut employee, json!({ "conditions": [mine] })).await;
    assert_eq!(found["total"], 1);

    // The sales team gets it, without the people of the first team.
    let mut body = ticket_details(&mut employee, "Link down", "No signal").await;
    body["team_id"] = sales["default_team_id"].clone();
    let moved = employee
        .put(&format!("/api/tickets/{id}"), body)
        .await
        .expect(200);
    assert_eq!(moved["assignees"], json!([]));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tickets_have_files_but_no_contacts(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_ticket(&mut admin, "Link down", "No signal").await;
    let query = format!("owner_kind=ticket&owner_id={id}");
    let upload = format!("/api/files?{query}&name=log.txt&audience=staff");
    admin
        .post_file(&upload, b"down since 9".to_vec())
        .await
        .expect(201);
    let files = admin.get(&format!("/api/files?{query}")).await.expect(200);
    assert_eq!(files[0]["name"], "log.txt");
    let contact = json!({ "owner": { "kind": "ticket", "id": id }, "contact": { "name": "Asha" } });
    admin.post("/api/contacts", contact).await.expect(409);

    admin
        .delete(&format!("/api/tickets/{id}"))
        .await
        .expect(204);
    admin.get(&format!("/api/tickets/{id}")).await.expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tickets_need_their_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let id = add_ticket(&mut admin, "Link down", "No signal").await;
    let body = ticket_details(&mut admin, "Link down", "Mine").await;
    let change = status_change(&mut admin, "Open", "In progress").await;
    let path = format!("/api/tickets/{id}");

    let mut reader = app.signed_in_with("r@example.com", &["tickets.view"]).await;
    reader.get(&path).await.expect(200);
    let mut stranger = app.signed_in_with("s@example.com", &["users.view"]).await;
    // Customers have endpoints of their own, which leave out what is internal.
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    for client in [&mut stranger, &mut customer] {
        for read in [
            "/api/ticket-fields".to_owned(),
            "/api/ticket-tags".to_owned(),
            "/api/ticket-people".to_owned(),
            "/api/ticket-views".to_owned(),
            "/api/ticket-options".to_owned(),
            path.clone(),
            format!("{path}/timeline"),
            format!("{path}/candidates"),
        ] {
            client.get(&read).await.expect(403);
        }
        let query = json!({ "query": {}, "group_by": "status", "columns": [] });
        for read in ["search", "groups", "export"] {
            let path = format!("/api/tickets/{read}");
            client.post(&path, query.clone()).await.expect(403);
        }
    }
    let files = format!("/api/files?owner_kind=ticket&owner_id={id}");
    stranger.get(&files).await.expect(403);
    customer.get(&files).await.expect(404);
    for client in [&mut reader, &mut stranger, &mut customer] {
        client.post("/api/tickets", body.clone()).await.expect(403);
        client.put(&path, body.clone()).await.expect(403);
        client.delete(&path).await.expect(403);
        let status = format!("{path}/status");
        client.post(&status, change.clone()).await.expect(403);
        let entries = format!("{path}/entries");
        let note = json!({ "body": "Hello" });
        client.post(&entries, note).await.expect(403);
        assign(client, id, &[], 403).await;
        let tags = json!({ "tags": ["VIP"] });
        client.put(&format!("{path}/tags"), tags).await.expect(403);
        let merge = json!({ "into_id": id });
        client
            .post(&format!("{path}/merge"), merge)
            .await
            .expect(403);
        let many = json!({ "ticket_ids": [id], "change": { "kind": "team", "team_id": null } });
        client.post("/api/tickets/changes", many).await.expect(403);
    }
}
