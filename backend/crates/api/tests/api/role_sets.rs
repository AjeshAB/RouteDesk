//! Managing role sets.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::TestApp;

fn set(name: &str, roles: &[Uuid]) -> Value {
    json!({ "name": name, "description": "", "role_ids": roles })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn role_sets_can_be_managed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let network = app.role_id("Network employee").await;
    let customer = app.role_id("Customer").await;

    let created = admin
        .post("/api/role-sets", set("Night shift", &[staff, network]))
        .await
        .expect(201);
    assert_eq!(created["roles"].as_array().unwrap().len(), 2);
    admin
        .post("/api/role-sets", set("night SHIFT", &[staff]))
        .await
        .expect(422);
    admin
        .post("/api/role-sets", set("Mixed", &[staff, customer]))
        .await
        .expect(422);

    let path = format!("/api/role-sets/{}", created["id"].as_str().unwrap());
    let changed = admin
        .put(&path, set("Day shift", &[staff]))
        .await
        .expect(200);
    assert_eq!(changed["name"], "Day shift");
    admin.delete(&path).await.expect(204);
    assert_eq!(admin.get("/api/role-sets").await.expect(200), json!([]));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn viewing_does_not_allow_changing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut viewer = app.signed_in_with("v@example.com", &["roles.view"]).await;
    let staff = app.role_id("Staff").await;
    viewer.get("/api/role-sets").await.expect(200);
    viewer
        .post("/api/role-sets", set("X", &[staff]))
        .await
        .expect(403);
}
