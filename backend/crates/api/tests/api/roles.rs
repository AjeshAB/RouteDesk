//! Managing roles.

use domain::access::{Permission, Portal};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::TestApp;

fn role(name: &str, portal: &str, permissions: &[&str]) -> Value {
    json!({ "name": name, "description": "", "portal": portal, "permissions": permissions })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_custom_role_works_from_the_next_request(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let created = admin
        .post("/api/roles", role("Auditor", "operations", &["users.edit"]))
        .await
        .expect(201);
    // Editing needs viewing, so that was added.
    assert_eq!(created["permissions"], json!(["users.edit", "users.view"]));
    let id = created["id"].as_str().unwrap();

    app.add_user("asha@example.com", id.parse().unwrap()).await;
    let mut asha = app.logged_in("asha@example.com").await;
    asha.get("/api/users").await.expect(200);
    asha.get("/api/devices").await.expect(403);

    admin
        .put(
            &format!("/api/roles/{id}"),
            role("Auditor", "operations", &["devices.view"]),
        )
        .await
        .expect(200);
    asha.get("/api/users").await.expect(403);
    asha.get("/api/devices").await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn invalid_roles_are_explained(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    for (body, field) in [
        (role("staff", "operations", &["users.view"]), "name"),
        (role("New", "operations", &[]), "permissions"),
        (role("New", "operations", &["users.fly"]), "permissions"),
        (role("New", "customer", &["users.view"]), "permissions"),
    ] {
        let error = admin.post("/api/roles", body).await.expect(422);
        assert!(error["fields"][field].is_string(), "{error}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn role_managers_cannot_give_themselves_more(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut manager = app
        .signed_in_with(
            "m@example.com",
            &["roles.create", "roles.edit", "roles.delete"],
        )
        .await;

    manager
        .post("/api/roles", role("Boss", "operations", &["users.edit"]))
        .await
        .expect(403);
    // A role that can do more than they can is out of reach entirely.
    let staff = app.role_id("Staff").await;
    manager
        .put(
            &format!("/api/roles/{staff}"),
            role("Staff", "operations", &["roles.view"]),
        )
        .await
        .expect(403);
    manager
        .delete(&format!("/api/roles/{staff}"))
        .await
        .expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn admin_is_protected_and_presets_are_not(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let admin_path = format!("/api/roles/{}", app.role_id("Admin").await);
    admin
        .put(&admin_path, role("Admin", "operations", &["users.view"]))
        .await
        .expect(403);
    admin.delete(&admin_path).await.expect(403);

    let staff_path = format!("/api/roles/{}", app.role_id("Staff").await);
    admin.delete(&staff_path).await.expect(204);
    admin.get(&staff_path).await.expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_role_in_use_cannot_be_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    app.add_user("ravi@example.com", staff).await;
    admin
        .delete(&format!("/api/roles/{staff}"))
        .await
        .expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn preset_roles_only_use_permissions_that_exist(pool: PgPool) {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT roles.name, roles.portal, permission
         FROM role_permissions JOIN roles ON roles.id = role_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(!rows.is_empty());
    for (name, portal, key) in rows {
        assert!(Permission::find(&key).is_some(), "{name}: {key}");
        let portal: Portal = portal.parse().unwrap();
        let (_, action) = domain::access::catalogue::find_action(&key).unwrap();
        assert!(action.audience.includes(portal), "{name}: {key}");
    }
}
