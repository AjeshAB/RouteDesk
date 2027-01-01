//! Fields that an administrator adds, hides or requires.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{TestApp, TestClient, add_link, add_location, add_project};

/// A text field for links that staff fill in.
fn gate_code(rule: Value) -> Value {
    json!({
        "label": "Gate code", "group_key": "extra", "is_internal": false, "rule": rule,
    })
}

/// Shown, and required from the given moment.
fn required(from: Value) -> Value {
    json!({ "is_shown": true, "required_from": from })
}

/// Adds a field and returns the name under which records store it.
async fn add_field(client: &mut TestClient, record: &str, field: Value) -> (Value, String) {
    let body = json!({ "record": record, "type": "text", "field": field });
    let created = client.post("/api/custom-fields", body).await.expect(201);
    let key = format!("extra_{}", created["id"].as_str().unwrap().replace('-', ""));
    (created, key)
}

/// Keys of the fields of one kind of record.
async fn keys(client: &mut TestClient, record: &str) -> Vec<String> {
    let records = client.get("/api/fields").await.expect(200);
    let record = records
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["record"] == record)
        .unwrap();
    record["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["fields"].as_array().unwrap())
        .map(|field| field["key"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_added_field_works_like_a_built_in_one(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (created, key) = add_field(&mut admin, "project", gate_code(required(Value::Null))).await;
    assert!(keys(&mut admin, "project").await.contains(&key));
    assert!(!keys(&mut admin, "link").await.contains(&key));

    // Names are unique within a kind of record.
    let again = json!({
        "record": "project", "type": "date", "field": gate_code(required(Value::Null)),
    });
    let error = admin.post("/api/custom-fields", again).await.expect(422);
    assert!(error["fields"]["label"].is_string());

    let id = add_project(&mut admin, "Acme").await;
    let path = format!("/api/projects/{id}");
    let filled = json!({ "name": "Acme", "status": "active", "details": { &key: " 4711 " } });
    let project = admin.put(&path, filled).await.expect(200);
    assert_eq!(project["details"][&key], "4711");

    // A customer sees it until it is made internal.
    let mut customer = app.customer_of("c@example.com", &[id]).await;
    let seen = customer.get(&path).await.expect(200);
    assert_eq!(seen["details"][&key], "4711");
    let mut internal = gate_code(required(Value::Null));
    internal["is_internal"] = json!(true);
    let field_path = format!("/api/custom-fields/{}", created["id"].as_str().unwrap());
    admin.put(&field_path, internal).await.expect(200);
    let seen = customer.get(&path).await.expect(200);
    assert!(seen["details"].get(&key).is_none());
    assert!(!keys(&mut customer, "project").await.contains(&key));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_required_field_stops_saving_and_a_hidden_one_keeps_its_value(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_project(&mut admin, "Acme").await;
    let path = format!("/api/projects/{id}");
    let body = |details: Value| json!({ "name": "Acme", "status": "active", "details": details });
    admin
        .put(&path, body(json!({ "industry": "Retail" })))
        .await
        .expect(200);

    let rule_path = "/api/fields/project/industry";
    admin
        .put(rule_path, required(json!("start")))
        .await
        .expect(200);
    let error = admin.put(&path, body(json!({}))).await.expect(422);
    assert!(error["fields"]["industry"].is_string());
    // Projects have no stages, and hidden fields cannot be filled in.
    admin
        .put(rule_path, required(json!("live")))
        .await
        .expect(422);
    let hidden_and_required = json!({ "is_shown": false, "required_from": "start" });
    admin.put(rule_path, hidden_and_required).await.expect(422);

    let hidden = json!({ "is_shown": false, "required_from": null });
    admin.put(rule_path, hidden.clone()).await.expect(200);
    let project = admin.get(&path).await.expect(200);
    assert_eq!(project["details"]["industry"], "Retail");
    let mut customer = app.customer_of("c@example.com", &[id]).await;
    let seen = customer.get(&path).await.expect(200);
    assert!(seen["details"].get("industry").is_none());

    admin
        .put("/api/fields/project/unknown", hidden)
        .await
        .expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_waits_for_the_details_of_its_next_stage(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (_, key) = add_field(&mut admin, "link", gate_code(required(json!("ordered")))).await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let path = format!(
        "/api/links/{}",
        add_link(&mut admin, location, "Primary").await
    );
    let stages = format!("{path}/stages");
    let step = |from: &str, to: &str| json!({ "from": from, "to": to, "note": "Because" });
    admin
        .post(&stages, step("requested", "feasibility"))
        .await
        .expect(200);
    let error = admin
        .post(&stages, step("feasibility", "ordered"))
        .await
        .expect(409);
    assert!(error["message"].as_str().unwrap().contains("Gate code"));
    // Giving up is always possible.
    admin
        .post(&stages, step("feasibility", "not_feasible"))
        .await
        .expect(200);
    admin
        .post(&stages, step("not_feasible", "feasibility"))
        .await
        .expect(200);

    let mut link = crate::support::link_details(&mut admin, "Primary").await;
    link["details"] = json!({ &key: "4711" });
    admin.put(&path, link).await.expect(200);
    admin
        .post(&stages, step("feasibility", "ordered"))
        .await
        .expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_people_with_the_permission_change_fields(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut editor = app
        .signed_in_with("lists@example.com", &["settings.view", "settings.edit"])
        .await;
    let body = json!({
        "record": "link", "type": "text", "field": gate_code(required(Value::Null)),
    });
    editor.post("/api/custom-fields", body).await.expect(403);
    editor
        .put("/api/fields/link/vlan", required(Value::Null))
        .await
        .expect(403);
}
