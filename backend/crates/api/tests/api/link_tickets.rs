//! Tickets that follow a new link through its stages.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_location, add_project, condition, id_of, join, link_details, search,
    status_change, ticket_option,
};

/// Adds a link that is not installed yet.
async fn request_link(client: &mut TestClient, location: Uuid, raise_ticket: bool) -> Uuid {
    let link = link_details(client, "Primary").await;
    let body = json!({
        "location_id": location, "is_installed": false, "raise_ticket": raise_ticket, "link": link,
    });
    id_of(&client.post("/api/links", body).await.expect(201))
}

async fn step(client: &mut TestClient, link: Uuid, from: &str, to: &str) {
    let body = json!({ "from": from, "to": to, "note": "Checked" });
    let path = format!("/api/links/{link}/stages");
    client.post(&path, body).await.expect(200);
}

/// The only ticket about a link.
async fn ticket_of(client: &mut TestClient, link: Uuid) -> Value {
    let body = json!({ "query": {}, "place": { "link_id": link } });
    let found = client.post("/api/tickets/search", body).await.expect(200);
    assert_eq!(found["total"], 1, "{found}");
    found["items"][0].clone()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_ticket_follows_its_link_until_it_is_live(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = request_link(&mut admin, location, true).await;

    let ticket = ticket_of(&mut admin, link).await;
    let id = id_of(&ticket);
    assert_eq!(ticket["type_name"], "New connection");
    assert_eq!(ticket["team_name"], "Feasibility Challengers");
    assert_eq!(ticket["link_stage"], "requested");
    assert_eq!(ticket["follows_link"], true);

    // Someone of the first team works on it, and does not go along.
    app.signed_in_with("f@example.com", &["tickets.view"]).await;
    let person = join(&app, &ticket["team_id"], "f@example.com", "employee").await;
    let path = format!("/api/tickets/{id}/assignees");
    let body = json!({ "user_ids": [person] });
    admin.put(&path, body).await.expect(200);

    step(&mut admin, link, "requested", "feasibility").await;
    step(&mut admin, link, "feasibility", "ordered").await;
    // Nobody is named for this stage, so the ticket stays.
    let ticket = ticket_of(&mut admin, link).await;
    assert_eq!(ticket["team_name"], "Feasibility Challengers");
    assert_eq!(ticket["assignees"][0]["id"], json!(person));
    step(&mut admin, link, "ordered", "installation").await;
    let ticket = ticket_of(&mut admin, link).await;
    assert_eq!(ticket["team_name"], "Delivery Masters");
    assert_eq!(ticket["assignees"], json!([]));
    let on_board = condition("link_stage", "is_any_of", &["installation"]);
    let found = search(&mut admin, json!({ "conditions": [on_board] })).await;
    assert_eq!(found["total"], 1);

    step(&mut admin, link, "installation", "noc_check").await;
    step(&mut admin, link, "noc_check", "live").await;
    let ticket = ticket_of(&mut admin, link).await;
    assert_eq!(ticket["status_group"], "resolved");

    let timeline = admin.get(&format!("/api/tickets/{id}/timeline")).await;
    let timeline = timeline.expect(200);
    let steps: Vec<_> = timeline["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| !item["step"].is_null())
        .map(|item| item["step"]["to_stage"].as_str().unwrap())
        .collect();
    assert_eq!(
        steps,
        [
            "live",
            "noc_check",
            "installation",
            "ordered",
            "feasibility",
            "requested"
        ]
    );

    // Blocking has nothing to do with the installation, a new one does.
    step(&mut admin, link, "live", "blocked").await;
    assert_eq!(
        ticket_of(&mut admin, link).await["status_group"],
        "resolved"
    );
    step(&mut admin, link, "blocked", "live").await;
    step(&mut admin, link, "live", "installation").await;
    let ticket = ticket_of(&mut admin, link).await;
    assert_eq!(ticket["status_name"], "Reopened");
    assert_eq!(ticket["team_name"], "Delivery Masters");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn links_do_not_need_a_ticket(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = request_link(&mut admin, location, false).await;
    assert_eq!(search(&mut admin, json!({})).await["total"], 0);

    // One that is raised later follows the link all the same.
    let kind = ticket_option(&mut admin, "types", "New connection").await;
    let body = json!({ "subject": "Kochi", "type_id": kind["id"], "link_id": link,
                       "priority_id": kind["default_priority_id"] });
    let ticket = admin.post("/api/tickets", body).await.expect(201);
    assert_eq!(ticket["follows_link"], true);
    step(&mut admin, link, "requested", "feasibility").await;
    step(&mut admin, link, "feasibility", "not_feasible").await;
    assert_eq!(ticket_of(&mut admin, link).await["status_name"], "Closed");

    // A ticket that staff closed themselves stays closed.
    step(&mut admin, link, "not_feasible", "feasibility").await;
    let change = status_change(&mut admin, "Reopened", "Closed").await;
    let path = format!("/api/tickets/{}/status", id_of(&ticket));
    admin.post(&path, change).await.expect(200);
    step(&mut admin, link, "feasibility", "ordered").await;
    assert_eq!(ticket_of(&mut admin, link).await["status_name"], "Closed");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn settings_decide_about_tickets_for_links(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let options = admin.get("/api/ticket-options").await.expect(200);
    let mut settings = options["settings"].clone();
    let team = settings["stage_teams"][0]["team_id"].clone();

    let twice = json!([{ "stage": "ordered", "team_id": team },
                       { "stage": "ordered", "team_id": team }]);
    let unknown = json!([{ "stage": "ordered", "team_id": Uuid::nil() }]);
    for wrong in [twice, unknown] {
        let mut body = settings.clone();
        body["stage_teams"] = wrong;
        admin.put("/api/ticket-settings", body).await.expect(422);
    }
    settings["connection_type_id"] = Value::Null;
    settings["stage_teams"] = json!([{ "stage": "ordered", "team_id": team }]);
    let saved = admin.put("/api/ticket-settings", settings.clone()).await;
    let saved = saved.expect(200);
    assert_eq!(saved["stage_teams"], settings["stage_teams"]);
    request_link(&mut admin, location, true).await;
    assert_eq!(search(&mut admin, json!({})).await["total"], 0);
}
