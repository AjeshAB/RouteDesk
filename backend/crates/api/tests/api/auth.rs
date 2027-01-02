//! Logging in and out, and changing one's own password.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{PASSWORD, TestApp};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn login_gives_access_until_logout(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;

    let me = admin.get("/api/auth/me").await.expect(200);
    assert_eq!(me["portal"], "operations");
    assert_eq!(me["role_names"], json!(["Admin"]));

    admin
        .post("/api/auth/logout", Value::Null)
        .await
        .expect(204);
    admin.get("/api/auth/me").await.expect(401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_get_the_customer_portal(pool: PgPool) {
    let app = TestApp::new(pool);
    app.add_user("shop@example.com", app.role_id("Customer").await)
        .await;
    let mut customer = app.logged_in("shop@example.com").await;

    let me = customer.get("/api/auth/me").await.expect(200);
    assert_eq!(me["portal"], "customer");
    customer.get("/api/users").await.expect(403);
    customer.get("/api/roles").await.expect(403);
    customer.get("/api/devices").await.expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn wrong_password_and_unknown_email_look_the_same(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let mut visitor = app.visitor();

    let wrong = visitor.login("admin@example.com", "nope").await.expect(401);
    let unknown = visitor
        .login("nobody@example.com", "nope")
        .await
        .expect(401);
    assert_eq!(wrong, unknown);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn repeated_failures_are_stopped_for_that_address_only(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let mut attacker = app.visitor();
    attacker.ip = "198.51.100.7".to_owned();
    for _ in 0..5 {
        attacker
            .login("admin@example.com", "guess")
            .await
            .expect(401);
    }

    // Even the right password is refused now, so guessing cannot continue.
    attacker
        .login("admin@example.com", PASSWORD)
        .await
        .expect(429);
    // The real person, elsewhere, is not locked out.
    app.logged_in("admin@example.com").await;
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn guesses_from_everywhere_cannot_lock_out_a_known_browser(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut laptop = app.admin().await;
    laptop
        .post("/api/auth/logout", Value::Null)
        .await
        .expect(204);
    // Strangers guess the Admin's password from many addresses.
    sqlx::query(
        "INSERT INTO failed_logins (email, ip)
         SELECT 'admin@example.com', '198.51.100.' || n FROM generate_series(1, 60) n",
    )
    .execute(&app.pool)
    .await
    .unwrap();

    // A new browser waits until the guessing stops.
    app.visitor()
        .login("admin@example.com", PASSWORD)
        .await
        .expect(429);
    // The Admin's own browser gave the right password before, so it still works.
    laptop
        .login("admin@example.com", PASSWORD)
        .await
        .expect(200);
    laptop.get("/api/auth/me").await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn guesses_sent_at_once_cannot_pass_the_limit_together(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let mut guesses = tokio::task::JoinSet::new();
    for _ in 0..12 {
        let mut attacker = app.visitor();
        attacker.ip = "198.51.100.8".to_owned();
        guesses.spawn(async move { attacker.login("admin@example.com", "guess").await.status });
    }

    let mut checked = 0;
    while let Some(status) = guesses.join_next().await {
        if status.unwrap() == 401 {
            checked += 1;
        }
    }
    // Only as many passwords were tried as one person may try in a row.
    assert!(checked <= 5, "{checked} guesses were checked");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn requests_from_other_websites_are_refused(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    admin.origin = "https://evil.test".to_owned();

    let error = admin
        .post("/api/auth/logout", Value::Null)
        .await
        .expect(403);
    assert_eq!(error["code"], "foreign_origin");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn unused_and_expired_sessions_end(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;

    sqlx::query("UPDATE sessions SET last_seen_at = now() - interval '25 hours'")
        .execute(&app.pool)
        .await
        .unwrap();
    admin.get("/api/auth/me").await.expect(401);

    sqlx::query("UPDATE sessions SET last_seen_at = now(), expires_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    admin.get("/api/auth/me").await.expect(401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn using_a_session_renews_it(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    sqlx::query("UPDATE sessions SET last_seen_at = now() - interval '23 hours'")
        .execute(&app.pool)
        .await
        .unwrap();

    admin.get("/api/auth/me").await.expect(200);
    let is_renewed: bool =
        sqlx::query_scalar("SELECT last_seen_at > now() - interval '1 minute' FROM sessions")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert!(is_renewed);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn changing_the_password_logs_out_other_devices(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut laptop = app.admin().await;
    let mut phone = app.logged_in("admin@example.com").await;
    let change = |current: &str| json!({ "current_password": current, "new_password": "another good password" });

    let error = laptop
        .post("/api/auth/change-password", change("wrong"))
        .await
        .expect(422);
    assert!(error["fields"]["current_password"].is_string());

    laptop
        .post("/api/auth/change-password", change(PASSWORD))
        .await
        .expect(204);
    laptop.get("/api/auth/me").await.expect(200);
    phone.get("/api/auth/me").await.expect(401);
}
