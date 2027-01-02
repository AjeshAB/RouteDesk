//! Links: their details, roles, stages and equipment.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    TestApp, TestClient, add_link, add_location, add_project, id_of, link_details, option_id,
};

/// Moves a link and returns it.
async fn advance(client: &mut TestClient, path: &str, from: &str, to: &str) -> Value {
    client
        .post(
            &format!("{path}/stages"),
            json!({ "from": from, "to": to, "note": "Because" }),
        )
        .await
        .expect(200)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_location_has_one_primary_but_several_backups(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let primary = add_link(&mut admin, location, "Primary").await;
    let secondary = add_link(&mut admin, location, "Secondary").await;
    add_link(&mut admin, location, "Backup").await;
    add_link(&mut admin, location, "Backup").await;

    let as_primary = link_details(&mut admin, "Primary").await;
    let error = admin
        .put(&format!("/api/links/{secondary}"), as_primary.clone())
        .await
        .expect(422);
    assert!(error["fields"]["role_id"].is_string());

    // Saving the primary itself is fine, and its role is free once it has ended.
    let path = format!("/api/links/{primary}");
    admin.put(&path, as_primary.clone()).await.expect(200);
    advance(&mut admin, &path, "requested", "feasibility").await;
    advance(&mut admin, &path, "feasibility", "not_feasible").await;
    admin
        .put(&format!("/api/links/{secondary}"), as_primary)
        .await
        .expect(200);
    // Now it cannot come back as a second primary.
    admin
        .post(
            &format!("{path}/stages"),
            json!({ "from": "not_feasible", "to": "feasibility" }),
        )
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_goes_from_request_to_termination(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let path = format!(
        "/api/links/{}",
        add_link(&mut admin, location, "Primary").await
    );

    for (from, to) in [
        ("requested", "feasibility"),
        ("feasibility", "ordered"),
        ("ordered", "installation"),
        ("installation", "noc_check"),
    ] {
        advance(&mut admin, &path, from, to).await;
    }
    let live = admin
        .post(
            &format!("{path}/stages"),
            json!({ "from": "noc_check", "to": "live", "happened_on": "2026-12-01" }),
        )
        .await
        .expect(200);
    assert_eq!(live["live_on"], "2026-12-01");
    advance(&mut admin, &path, "live", "blocked").await;
    let unblocked = advance(&mut admin, &path, "blocked", "live").await;
    assert_eq!(unblocked["live_on"], "2026-12-01");
    let ended = advance(&mut admin, &path, "live", "terminated").await;
    assert!(ended["terminated_on"].is_string());

    let stages = admin.get(&format!("{path}/stages")).await.expect(200);
    assert_eq!(stages["events"].as_array().unwrap().len(), 9);
    assert_eq!(stages["events"][0]["note"], "Because");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_step_needs_its_own_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let path = format!(
        "/api/links/{}",
        add_link(&mut admin, location, "Primary").await
    );
    let stages = format!("{path}/stages");
    advance(&mut admin, &path, "requested", "feasibility").await;
    advance(&mut admin, &path, "feasibility", "ordered").await;

    // Whoever asks for a link cannot approve its order.
    let mut editor = app.signed_in_with("e@example.com", &["links.edit"]).await;
    let seen = editor.get(&stages).await.expect(200);
    assert_eq!(seen["moves"], json!([]));
    let approve = json!({ "from": "ordered", "to": "installation" });
    editor.post(&stages, approve.clone()).await.expect(403);

    let mut approver = app
        .signed_in_with("a@example.com", &["links.approve_order"])
        .await;
    approver.post(&stages, approve.clone()).await.expect(200);
    // A second click, or a colleague on an old page.
    approver.post(&stages, approve).await.expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn links_that_work_already_start_live(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let mut link = link_details(&mut admin, "Primary").await;
    link["circuit_id"] = json!("CKT-77");
    link["details"] = json!({ "static_ipv4": "203.0.113.9", "installer_name": "Ravi",
                              "account_id": "ACC-4410", "notes": "Talk to the manager" });
    let new = |day: &str| json!({ "location_id": location, "is_installed": true, "live_on": day, "link": link });
    admin
        .post("/api/links", new("2999-01-01"))
        .await
        .expect(422);
    let created = admin
        .post("/api/links", new("2025-06-01"))
        .await
        .expect(201);
    assert_eq!(created["stage"], "live");
    assert_eq!(created["live_on"], "2025-06-01");

    for text in ["ckt-77", "203.0.113.9", "acc-4410", "jio", "kochi"] {
        let path = format!("/api/links?search={text}");
        assert_eq!(admin.get(&path).await.expect(200)["total"], 1, "{text}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_see_their_links_without_internal_facts(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    let own_site = add_location(&mut admin, own, "Kochi").await;
    let other_site = add_location(&mut admin, other, "Chennai").await;
    let link = add_link(&mut admin, own_site, "Primary").await;
    let foreign = add_link(&mut admin, other_site, "Primary").await;
    let path = format!("/api/links/{link}");
    let mut details = link_details(&mut admin, "Primary").await;
    details["details"] = json!({ "plan_name": "Gold", "notes": "Secret" });
    admin.put(&path, details.clone()).await.expect(200);
    advance(&mut admin, &path, "requested", "feasibility").await;

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    assert_eq!(customer.get("/api/links").await.expect(200)["total"], 1);
    let seen = customer.get(&path).await.expect(200);
    assert_eq!(seen["details"], json!({ "plan_name": "Gold" }));
    let stages = customer.get(&format!("{path}/stages")).await.expect(200);
    assert_eq!(stages["moves"], json!([]));
    assert_eq!(stages["events"][0]["note"], Value::Null);
    assert_eq!(stages["events"][0]["actor_name"], Value::Null);

    for end in ["", "/stages", "/equipment"] {
        customer
            .get(&format!("/api/links/{foreign}{end}"))
            .await
            .expect(404);
    }
    customer.put(&path, details).await.expect(403);
    customer.delete(&path).await.expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn equipment_belongs_to_a_link(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let list = format!("/api/links/{link}/equipment");
    let router = option_id(&mut admin, "equipment_type", "Router").await;
    let body = json!({ "type_id": router, "details": { "make": "TP-Link", "owner": "ISP" } });

    let created = admin.post(&list, body.clone()).await.expect(201);
    assert_eq!(created["type_name"], "Router");
    let path = format!("/api/equipment/{}", id_of(&created));
    let mut reader = app.signed_in_with("r@example.com", &["links.view"]).await;
    assert_eq!(
        reader.get(&list).await.expect(200)[0]["details"]["make"],
        "TP-Link"
    );
    reader.post(&list, body.clone()).await.expect(403);
    reader.put(&path, body).await.expect(403);
    reader.delete(&path).await.expect(403);
    admin.delete(&path).await.expect(204);
}
