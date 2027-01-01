//! Logged-in devices.

use sqlx::PgPool;

use crate::support::TestApp;

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_revoked_device_is_logged_out_on_its_next_request(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    app.add_user("ravi@example.com", app.role_id("Staff").await)
        .await;
    let mut laptop = app.logged_in("ravi@example.com").await;
    let mut phone = app.logged_in("ravi@example.com").await;

    let devices = admin.get("/api/devices").await.expect(200);
    assert_eq!(devices["total"], 3);
    let current: Vec<_> = devices["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|device| device["is_current"] == true)
        .collect();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0]["user_email"], "admin@example.com");

    // The most recently used one comes first: the phone.
    let ravis = admin.get("/api/devices?search=ravi").await.expect(200);
    let path = format!("/api/devices/{}", ravis["items"][0]["id"].as_str().unwrap());
    admin.delete(&path).await.expect(204);
    phone.get("/api/auth/me").await.expect(401);
    laptop.get("/api/auth/me").await.expect(200);
    admin.delete(&path).await.expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_admins_device_is_out_of_reach_for_others(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let mut manager = app
        .signed_in_with("m@example.com", &["devices.revoke"])
        .await;
    let found = manager.get("/api/devices?search=admin").await.expect(200);
    let path = format!("/api/devices/{}", found["items"][0]["id"].as_str().unwrap());
    manager.delete(&path).await.expect(403);
}
