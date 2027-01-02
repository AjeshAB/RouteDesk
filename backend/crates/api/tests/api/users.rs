//! Managing users.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{PASSWORD, TestApp};

/// Everything a user manager needs, without being an Admin.
const USER_MANAGER: &[&str] = &[
    "users.create",
    "users.edit",
    "users.reset_password",
    "devices.revoke",
];

fn details(email: &str, is_active: bool, roles: &[Uuid]) -> Value {
    json!({ "email": email, "full_name": "Asha", "is_active": is_active, "role_ids": roles })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_new_user_must_replace_the_temporary_password(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let created = admin
        .post("/api/users", details("Asha@Example.com", true, &[staff]))
        .await
        .expect(201);
    assert_eq!(created["user"]["email"], "asha@example.com");
    let temporary = created["temporary_password"].as_str().unwrap();

    let mut asha = app.visitor();
    asha.login("asha@example.com", temporary).await.expect(200);
    let error = asha.get("/api/modules").await.expect(403);
    assert_eq!(error["code"], "password_change_required");

    asha.post(
        "/api/auth/change-password",
        json!({ "current_password": temporary, "new_password": "my very own password" }),
    )
    .await
    .expect(204);
    asha.get("/api/modules").await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn invalid_details_are_explained(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let customer = app.role_id("Customer").await;

    let taken = admin
        .post("/api/users", details("ADMIN@example.com", true, &[staff]))
        .await
        .expect(422);
    assert!(taken["fields"]["email"].is_string());

    let mixed = admin
        .post(
            "/api/users",
            details("a@example.com", true, &[staff, customer]),
        )
        .await
        .expect(422);
    assert!(mixed["fields"]["role_ids"].is_string());

    let missing = admin
        .post("/api/users", details("a@example.com", true, &[Uuid::nil()]))
        .await
        .expect(422);
    assert!(missing["fields"]["role_ids"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_list_can_be_searched_and_filtered(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    app.add_user("ravi@example.com", staff).await;
    app.add_user("100%_real@example.com", staff).await;

    let found = admin.get("/api/users?search=RAVI").await.expect(200);
    assert_eq!(found["items"][0]["email"], "ravi@example.com");
    assert_eq!(found["total"], 1);
    // Special characters are ordinary text.
    let found = admin.get("/api/users?search=%25_").await.expect(200);
    assert_eq!(found["total"], 1);

    let path = format!("/api/users?role_id={staff}&page_size=1");
    let page = admin.get(&path).await.expect(200);
    assert_eq!(
        (
            page["total"].as_i64(),
            page["items"].as_array().unwrap().len()
        ),
        (Some(2), 1)
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn deactivating_logs_the_user_out_at_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let id = app.add_user("ravi@example.com", staff).await;
    let mut ravi = app.logged_in("ravi@example.com").await;

    admin
        .put(
            &format!("/api/users/{id}"),
            details("ravi@example.com", false, &[staff]),
        )
        .await
        .expect(200);
    ravi.get("/api/auth/me").await.expect(401);
    let error = app
        .visitor()
        .login("ravi@example.com", PASSWORD)
        .await
        .expect(403);
    assert_eq!(error["code"], "account_deactivated");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn changing_someone_elses_email_needs_the_right_to_reset_passwords(pool: PgPool) {
    let app = TestApp::new(pool);
    // Changes are refused while no Admin is left, so one must exist.
    app.admin().await;
    // A role the editor may hand out, so only the email is in question.
    let staff = app.add_role("Reader", &["users.view"]).await;
    let id = app.add_user("ravi@example.com", staff).await;
    let mut ravi = app.logged_in("ravi@example.com").await;
    let mut editor = app
        .signed_in_with("editor@example.com", &["users.view", "users.edit"])
        .await;
    let path = format!("/api/users/{id}");

    // Otherwise the editor could send Ravi's reset link to their own address.
    editor
        .put(&path, details("editor+ravi@example.com", true, &[staff]))
        .await
        .expect(403);
    editor
        .put(&path, details("ravi@example.com", true, &[staff]))
        .await
        .expect(200);
    ravi.get("/api/auth/me").await.expect(200);

    let mut manager = app
        .signed_in_with(
            "manager@example.com",
            &["users.view", "users.edit", "users.reset_password"],
        )
        .await;
    manager
        .put(&path, details("ravi.new@example.com", true, &[staff]))
        .await
        .expect(200);
    // Ravi notices at once, because the change ends every open session.
    ravi.get("/api/auth/me").await.expect(401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn user_managers_cannot_reach_beyond_their_own_access(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut manager = app
        .signed_in_with("manager@example.com", USER_MANAGER)
        .await;
    let admin_role = app.role_id("Admin").await;
    let staff = app.role_id("Staff").await;
    let small_role = app.add_role("Small", &["users.view"]).await;

    // Giving roles they could not have themselves.
    for role in [admin_role, staff] {
        manager
            .post("/api/users", details("x@example.com", true, &[role]))
            .await
            .expect(403);
    }
    // Taking over someone more powerful.
    let admin_id = admin.get("/api/auth/me").await.expect(200)["id"].clone();
    let admin_path = format!("/api/users/{}", admin_id.as_str().unwrap());
    manager
        .post(&format!("{admin_path}/reset-password"), Value::Null)
        .await
        .expect(403);
    manager
        .put(
            &admin_path,
            details("mine@example.com", true, &[small_role]),
        )
        .await
        .expect(403);

    // Within their own access it works.
    manager
        .post("/api/users", details("x@example.com", true, &[small_role]))
        .await
        .expect(201);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn nobody_can_change_their_own_access(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let admin_role = app.role_id("Admin").await;
    let staff = app.role_id("Staff").await;
    let id = admin.get("/api/auth/me").await.expect(200)["id"].clone();
    let path = format!("/api/users/{}", id.as_str().unwrap());

    admin
        .put(&path, details("admin@example.com", false, &[admin_role]))
        .await
        .expect(403);
    admin
        .put(&path, details("admin@example.com", true, &[staff]))
        .await
        .expect(403);
    // Their name is fine.
    admin
        .put(&path, details("admin@example.com", true, &[admin_role]))
        .await
        .expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn changes_are_logged_without_secrets(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let id = app.add_user("ravi@example.com", staff).await;
    let path = format!("/api/users/{id}");

    admin
        .put(&path, details("ravi@example.com", true, &[staff]))
        .await
        .expect(200);
    admin
        .post(&format!("{path}/reset-password"), Value::Null)
        .await
        .expect(200);

    let entries: Vec<(String, Value)> =
        sqlx::query_as("SELECT action, changes FROM change_log WHERE entity_id = $1 ORDER BY id")
            .bind(id)
            .fetch_all(&app.pool)
            .await
            .unwrap();
    assert_eq!(
        entries,
        [
            (
                "updated".to_owned(),
                json!({ "full_name": { "from": "Test Person", "to": "Asha" } })
            ),
            ("password_changed".to_owned(), json!({})),
        ]
    );
}
