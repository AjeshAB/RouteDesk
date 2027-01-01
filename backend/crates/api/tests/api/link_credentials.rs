//! Stored passwords: who can read them, and what is left behind.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_link, add_location, add_project, id_of};

const SECRET: &str = " hunter2 ";

/// Adds a link and returns its id and that of its project.
async fn link(client: &mut TestClient) -> (Uuid, Uuid) {
    let project = add_project(client, "Acme").await;
    let location = add_location(client, project, "Kochi").await;
    (add_link(client, location, "Primary").await, project)
}

/// Adds a login with [`SECRET`] and returns its path.
async fn add_login(client: &mut TestClient, link: Uuid, kind: &str) -> String {
    let created = client
        .post(
            &format!("/api/links/{link}/credentials"),
            json!({ "kind": kind, "name": "Office", "password": SECRET }),
        )
        .await
        .expect(201);
    assert_eq!(created["has_password"], true);
    assert!(!created.to_string().contains("hunter2"));
    format!("/api/credentials/{}", id_of(&created))
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn passwords_are_encrypted_and_every_look_is_recorded(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (link, _) = link(&mut admin).await;
    let path = add_login(&mut admin, link, "wifi").await;

    let revealed = admin
        .post(&format!("{path}/reveal"), Value::Null)
        .await
        .expect(200);
    assert_eq!(revealed["password"], SECRET);

    let stored: Vec<u8> = sqlx::query_scalar("SELECT ciphertext FROM link_credential_passwords")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert!(!String::from_utf8_lossy(&stored).contains("hunter2"));

    let history = admin
        .get(&format!("/api/history?entity_type=link&entity_id={link}"))
        .await
        .expect(200);
    assert_eq!(history["items"][0]["action"], "password_revealed");
    assert_eq!(history["items"][0]["actor_name"], "Test Person");
    assert!(!history.to_string().contains("hunter2"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn wifi_and_router_passwords_have_separate_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (link, project) = link(&mut admin).await;
    let wifi = add_login(&mut admin, link, "wifi").await;
    let router = add_login(&mut admin, link, "router").await;

    let mut support = app
        .signed_in_with(
            "s@example.com",
            &["links.edit", "links.reveal_wifi_passwords"],
        )
        .await;
    support
        .post(&format!("{wifi}/reveal"), Value::Null)
        .await
        .expect(200);
    support
        .post(&format!("{router}/reveal"), Value::Null)
        .await
        .expect(403);
    // Relabelling the router as Wi-Fi does not open it either.
    support
        .put(&router, json!({ "kind": "wifi", "name": "Office" }))
        .await
        .expect(403);

    let mut customer = app.customer_of("c@example.com", &[project]).await;
    customer
        .get(&format!("/api/links/{link}/credentials"))
        .await
        .expect(403);
    customer
        .post(&format!("{wifi}/reveal"), Value::Null)
        .await
        .expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_password_is_kept_replaced_or_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let (link, _) = link(&mut admin).await;
    let path = add_login(&mut admin, link, "wifi").await;
    let reveal = format!("{path}/reveal");

    let kept = json!({ "kind": "wifi", "name": "Guest" });
    admin.put(&path, kept).await.expect(200);
    let shown = admin.post(&reveal, Value::Null).await.expect(200);
    assert_eq!(shown["password"], SECRET);

    let replaced = json!({ "kind": "wifi", "name": "Guest", "password": "new one" });
    admin.put(&path, replaced).await.expect(200);
    let shown = admin.post(&reveal, Value::Null).await.expect(200);
    assert_eq!(shown["password"], "new one");

    let removed = json!({ "kind": "wifi", "name": "Guest", "password": "" });
    let login = admin.put(&path, removed).await.expect(200);
    assert_eq!(login["has_password"], false);
    admin.post(&reveal, Value::Null).await.expect(404);
    admin.delete(&path).await.expect(204);
}
