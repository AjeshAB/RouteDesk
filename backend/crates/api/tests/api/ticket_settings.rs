//! The lists that shape tickets, and the rules that keep them usable.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    TestApp, TestClient, add_ticket, id_of, status_change, ticket_details, ticket_option,
};

/// Changes one entry of a list. `part` replaces the named values.
async fn change(
    client: &mut TestClient,
    list: &str,
    name: &str,
    part: Value,
    status: u16,
) -> Value {
    let mut item = ticket_option(client, list, name).await;
    for (key, value) in part.as_object().unwrap() {
        item[key] = value.clone();
    }
    let address = match list {
        "statuses" => "ticket-statuses",
        "types" => "ticket-types",
        "priorities" => "ticket-priorities",
        _ => "ticket-entry-types",
    };
    let path = format!("/api/{address}/{}", id_of(&item));
    client.put(&path, item).await.expect(status)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn people_invent_their_own_statuses(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let body = json!({
        "name": " Waiting for ISP ", "colour": "pink", "group": "paused", "position": 7,
        "requires_note": false, "is_active": true,
    });
    let created = admin
        .post("/api/ticket-statuses", body.clone())
        .await
        .expect(201);
    assert_eq!(created["name"], "Waiting for ISP");
    let taken = admin.post("/api/ticket-statuses", body).await.expect(422);
    assert!(taken["fields"]["name"].is_string());

    let id = add_ticket(&mut admin, "Link down", "No signal").await;
    let wait = status_change(&mut admin, "Open", "Waiting for ISP").await;
    let path = format!("/api/tickets/{id}/status");
    admin.post(&path, wait).await.expect(200);

    // Tickets follow a new name, but what the status means is fixed by now.
    change(
        &mut admin,
        "statuses",
        "Waiting for ISP",
        json!({ "group": "resolved" }),
        422,
    )
    .await;
    change(
        &mut admin,
        "statuses",
        "Waiting for ISP",
        json!({ "name": "With the ISP", "is_active": false }),
        200,
    )
    .await;
    let ticket = admin.get(&format!("/api/tickets/{id}")).await.expect(200);
    assert_eq!(ticket["status_name"], "With the ISP");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tickets_can_always_start_and_end(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let off = json!({ "is_active": false });
    change(&mut admin, "statuses", "Closed", off.clone(), 409).await;
    change(&mut admin, "statuses", "Open", off.clone(), 409).await;
    change(&mut admin, "priorities", "High", off.clone(), 409).await;
    change(&mut admin, "priorities", "Low", off.clone(), 200).await;

    let started = ticket_option(&mut admin, "statuses", "In progress").await;
    let reopened = ticket_option(&mut admin, "statuses", "Reopened").await;
    let closed = ticket_option(&mut admin, "statuses", "Closed").await;
    let wrong = json!({ "code_prefix": "HD", "new_status_id": closed["id"],
                        "reopen_status_id": reopened["id"], "reopen_days": 7, "warn_percent": 80 });
    admin.put("/api/ticket-settings", wrong).await.expect(422);
    let right = json!({ "code_prefix": "hd", "new_status_id": started["id"],
                        "reopen_status_id": reopened["id"], "reopen_days": 7, "warn_percent": 80 });
    admin.put("/api/ticket-settings", right).await.expect(200);
    change(&mut admin, "statuses", "Open", off, 200).await;
    let body = ticket_details(&mut admin, "Link down", "No signal").await;
    let ticket = admin.post("/api/tickets", body).await.expect(201);
    assert_eq!(ticket["code"], "HD-1001");
    assert_eq!(ticket["status_name"], "In progress");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_type_limits_statuses_moves_and_fields(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut ids = Vec::new();
    for name in ["Open", "In progress", "Closed"] {
        ids.push(ticket_option(&mut admin, "statuses", name).await["id"].clone());
    }
    let limits = json!({
        "status_ids": ids,
        "moves": [{ "from": ids[0], "to": ids[1] }, { "from": ids[1], "to": ids[2] }],
        "hidden_fields": ["cause", "contact_name"],
    });
    change(&mut admin, "types", "Link down", limits, 200).await;
    change(
        &mut admin,
        "types",
        "Link down",
        json!({ "hidden_fields": ["nonsense"] }),
        422,
    )
    .await;
    change(
        &mut admin,
        "types",
        "Link down",
        json!({ "status_ids": [ids[0]] }),
        409,
    )
    .await;

    let id = add_ticket(&mut admin, "Link down", "No signal").await;
    let path = format!("/api/tickets/{id}/status");
    for (to, status) in [("Closed", 409), ("Quarantined", 409), ("In progress", 200)] {
        let step = status_change(&mut admin, "Open", to).await;
        admin.post(&path, step).await.expect(status);
    }
    let close = status_change(&mut admin, "In progress", "Closed").await;
    admin.post(&path, close).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_team_passes_its_tickets_on_before_it_ends(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let kind = ticket_option(&mut admin, "types", "General request").await;
    let path = format!("/api/teams/{}", kind["default_team_id"].as_str().unwrap());
    let mut team = admin.get(&path).await.expect(200);
    team["is_active"] = json!(false);

    let id = add_ticket(&mut admin, "General request", "New router").await;
    admin.put(&path, team.clone()).await.expect(409);
    let mut body = ticket_details(&mut admin, "General request", "New router").await;
    body["team_id"] = Value::Null;
    admin
        .put(&format!("/api/tickets/{id}"), body)
        .await
        .expect(200);
    // New tickets would still go there.
    admin.put(&path, team.clone()).await.expect(409);
    let none = json!({ "default_team_id": null });
    change(&mut admin, "types", "General request", none, 200).await;
    admin.put(&path, team).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn settings_need_their_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut staff = app
        .signed_in_with("s@example.com", &["tickets.view", "tickets.edit"])
        .await;
    for (list, name) in [
        ("statuses", "Open"),
        ("types", "Link down"),
        ("priorities", "High"),
        ("entry_types", "Site visit"),
    ] {
        change(&mut staff, list, name, json!({}), 403).await;
    }
    let status = ticket_option(&mut staff, "statuses", "Open").await;
    for address in ["ticket-statuses", "ticket-priorities"] {
        let path = format!("/api/{address}");
        staff.post(&path, status.clone()).await.expect(403);
    }
    let settings = staff.get("/api/ticket-options").await.expect(200)["settings"].clone();
    staff
        .put("/api/ticket-settings", settings)
        .await
        .expect(403);
}
