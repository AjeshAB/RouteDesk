//! The forgotten password flow.

use std::time::Duration;

use serde_json::json;
use sqlx::PgPool;

use crate::support::{PASSWORD, TestApp};

const NEW_PASSWORD: &str = "a brand new password";

/// Asks for a link and returns its secret, or `None` if no email was sent.
async fn request_link(app: &TestApp, email: &str) -> Option<String> {
    let already_sent = app.mailer.sent().len();
    app.visitor()
        .post("/api/auth/forgot-password", json!({ "email": email }))
        .await
        .expect(204);
    // Email goes out in the background, so give it a moment.
    for _ in 0..20 {
        if let Some(message) = app.mailer.sent().get(already_sent) {
            assert_eq!(message.to, email);
            let after = message.body.split_once("#token=").unwrap().1;
            return after.lines().next().map(str::to_owned);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_sets_a_new_password_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut old_device = app.admin().await;
    let token = request_link(&app, "admin@example.com").await.unwrap();
    let reset = json!({ "token": token, "new_password": NEW_PASSWORD });

    // A refused password must not use up the link.
    app.visitor()
        .post(
            "/api/auth/reset-password",
            json!({ "token": token, "new_password": "short" }),
        )
        .await
        .expect(422);
    app.visitor()
        .post("/api/auth/reset-password", reset.clone())
        .await
        .expect(204);

    old_device.get("/api/auth/me").await.expect(401);
    let mut visitor = app.visitor();
    visitor
        .login("admin@example.com", PASSWORD)
        .await
        .expect(401);
    visitor
        .login("admin@example.com", NEW_PASSWORD)
        .await
        .expect(200);
    app.visitor()
        .post("/api/auth/reset-password", reset)
        .await
        .expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn unknown_and_deactivated_accounts_get_no_email(pool: PgPool) {
    let app = TestApp::new(pool);
    let id = app
        .add_user("gone@example.com", app.role_id("Staff").await)
        .await;
    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1")
        .bind(id)
        .execute(&app.pool)
        .await
        .unwrap();

    assert_eq!(request_link(&app, "nobody@example.com").await, None);
    assert_eq!(request_link(&app, "gone@example.com").await, None);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn expired_links_are_refused_and_requests_are_limited(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let token = request_link(&app, "admin@example.com").await.unwrap();
    sqlx::query("UPDATE password_resets SET expires_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    app.visitor()
        .post(
            "/api/auth/reset-password",
            json!({ "token": token, "new_password": NEW_PASSWORD }),
        )
        .await
        .expect(409);

    assert!(request_link(&app, "admin@example.com").await.is_some());
    assert!(request_link(&app, "admin@example.com").await.is_some());
    assert_eq!(request_link(&app, "admin@example.com").await, None);
}
