//! Two-step sign-in: setting it up, logging in with a code, backup codes, roles
//! that need it, and resets by an administrator.

use common::security::AuthenticatorKey;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{PASSWORD, TestApp, TestClient, TestResponse};

/// What setting up gave a person.
struct Enrolled {
    /// The secret, as an app would be given it.
    secret: String,
    /// The first backup codes.
    backup_codes: Vec<String>,
}

/// The code that an app with this secret shows now.
fn code_now(secret: &str) -> String {
    let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap();
    AuthenticatorKey::from_secret_text(secret, "anyone@example.com")
        .unwrap()
        .code_at(now)
}

/// Forgets which code was used last, so a test can use the current code again
/// without waiting 30 seconds.
async fn forget_used_codes(app: &TestApp) {
    sqlx::query("UPDATE user_two_factor SET last_used_step = NULL")
        .execute(&app.pool)
        .await
        .unwrap();
}

/// Sets up two-step sign-in for the person behind `client`.
async fn enrol(app: &TestApp, client: &mut TestClient) -> Enrolled {
    let setup = client
        .post("/api/two-factor/setup", Value::Null)
        .await
        .expect(200);
    let secret = setup["secret"].as_str().unwrap().to_owned();
    let confirmed = client
        .post(
            "/api/two-factor/confirm",
            json!({ "code": code_now(&secret) }),
        )
        .await
        .expect(200);
    forget_used_codes(app).await;
    Enrolled {
        secret,
        backup_codes: confirmed["backup_codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|code| code.as_str().unwrap().to_owned())
            .collect(),
    }
}

/// Gives the password on a new device. Returns the device and whether a code
/// is needed next.
async fn enter_password(app: &TestApp, email: &str) -> (TestClient, bool) {
    let mut client = app.visitor();
    let answer = client.login(email, PASSWORD).await.expect(200);
    (client, answer["code_needed"] == true)
}

/// Sends the second step of a login.
async fn send_code(client: &mut TestClient, code: &str) -> TestResponse {
    client
        .post("/api/auth/login/code", json!({ "code": code }))
        .await
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn once_set_up_a_login_needs_a_code(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut laptop = app.admin().await;
    let mut phone = app.logged_in("admin@example.com").await;

    let status = laptop.get("/api/two-factor").await.expect(200);
    assert_eq!(status["is_enabled"], false);
    let setup = laptop
        .post("/api/two-factor/setup", Value::Null)
        .await
        .expect(200);
    assert!(setup["qr_code_svg"].as_str().unwrap().contains("<svg"));
    let secret = setup["secret"].as_str().unwrap();
    assert!(
        setup["setup_address"]
            .as_str()
            .unwrap()
            .contains(&format!("secret={secret}"))
    );

    let wrong = laptop
        .post("/api/two-factor/confirm", json!({ "code": "000000" }))
        .await;
    if code_now(secret) != "000000" {
        assert!(wrong.expect(422)["fields"]["code"].is_string());
    }
    let confirmed = laptop
        .post(
            "/api/two-factor/confirm",
            json!({ "code": code_now(secret) }),
        )
        .await
        .expect(200);
    assert_eq!(confirmed["backup_codes"].as_array().unwrap().len(), 10);
    forget_used_codes(&app).await;

    // Devices that logged in without a code are logged out; this one stays.
    phone.get("/api/auth/me").await.expect(401);
    let me = laptop.get("/api/auth/me").await.expect(200);
    assert_eq!(me["two_factor_enabled"], true);

    let (mut tablet, code_needed) = enter_password(&app, "admin@example.com").await;
    assert!(code_needed);
    // The password alone gives no access.
    tablet.get("/api/auth/me").await.expect(401);
    send_code(&mut tablet, "12345").await.expect(422);
    send_code(&mut tablet, &code_now(secret)).await.expect(204);
    tablet.get("/api/auth/me").await.expect(200);

    let devices = laptop.get("/api/devices").await.expect(200);
    let with_code = devices["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|device| device["used_two_factor"] == true)
        .count();
    assert_eq!(with_code, 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_code_works_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let enrolled = enrol(&app, &mut admin).await;
    let code = code_now(&enrolled.secret);

    let (mut first, _) = enter_password(&app, "admin@example.com").await;
    send_code(&mut first, &code).await.expect(204);
    // Somebody who watched it being typed cannot use it too.
    let (mut second, _) = enter_password(&app, "admin@example.com").await;
    send_code(&mut second, &code).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn backup_codes_stand_in_for_the_app_once_each(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let enrolled = enrol(&app, &mut admin).await;
    // Typed carelessly: small letters, spaces instead of dashes.
    let typed = enrolled.backup_codes[0].to_lowercase().replace('-', " ");

    let (mut first, _) = enter_password(&app, "admin@example.com").await;
    send_code(&mut first, &typed).await.expect(204);
    let (mut second, _) = enter_password(&app, "admin@example.com").await;
    send_code(&mut second, &enrolled.backup_codes[0])
        .await
        .expect(422);

    let status = admin.get("/api/two-factor").await.expect(200);
    assert_eq!(status["backup_codes_left"], 9);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn wrong_codes_are_stopped_after_five(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let enrolled = enrol(&app, &mut admin).await;

    for _ in 0..5 {
        // A new login each time does not reset the count.
        let (mut guesser, _) = enter_password(&app, "admin@example.com").await;
        send_code(&mut guesser, "ZZZZ-ZZZZ-ZZZZ").await.expect(422);
    }
    let (mut owner, _) = enter_password(&app, "admin@example.com").await;
    let error = send_code(&mut owner, &code_now(&enrolled.secret))
        .await
        .expect(429);
    assert_eq!(error["code"], "too_many_attempts");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_code_without_the_password_step_is_refused(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let enrolled = enrol(&app, &mut admin).await;

    let mut stranger = app.visitor();
    let error = send_code(&mut stranger, &code_now(&enrolled.secret))
        .await
        .expect(401);
    assert_eq!(error["code"], "login_expired");

    let (mut late, _) = enter_password(&app, "admin@example.com").await;
    sqlx::query("UPDATE login_challenges SET expires_at = now()")
        .execute(&app.pool)
        .await
        .unwrap();
    let error = send_code(&mut late, &code_now(&enrolled.secret))
        .await
        .expect(401);
    assert_eq!(error["code"], "login_expired");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn new_backup_codes_and_turning_off_need_password_and_code(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let enrolled = enrol(&app, &mut admin).await;
    let with = |password: &str, code: &str| json!({ "password": password, "code": code });

    let error = admin
        .post(
            "/api/two-factor/backup-codes",
            with("wrong", &code_now(&enrolled.secret)),
        )
        .await
        .expect(422);
    assert!(error["fields"]["password"].is_string());
    let replaced = admin
        .post(
            "/api/two-factor/backup-codes",
            with(PASSWORD, &code_now(&enrolled.secret)),
        )
        .await
        .expect(200);
    forget_used_codes(&app).await;
    let new_codes = replaced["backup_codes"].as_array().unwrap();
    assert_eq!(new_codes.len(), 10);

    // The old codes stopped working.
    let (mut device, _) = enter_password(&app, "admin@example.com").await;
    send_code(&mut device, &enrolled.backup_codes[1])
        .await
        .expect(422);

    admin
        .post(
            "/api/two-factor/turn-off",
            with(PASSWORD, new_codes[0].as_str().unwrap()),
        )
        .await
        .expect(204);
    let (_, code_needed) = enter_password(&app, "admin@example.com").await;
    assert!(!code_needed);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_role_can_insist_on_it(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    app.add_user("ravi@example.com", staff).await;
    let mut ravi = app.logged_in("ravi@example.com").await;
    ravi.get("/api/modules").await.expect(200);

    let role = admin
        .put(
            &format!("/api/roles/{staff}/two-factor"),
            json!({ "is_required": true }),
        )
        .await
        .expect(200);
    assert_eq!(role["requires_two_factor"], true);

    // From the very next request, only the setup is open.
    let error = ravi.get("/api/modules").await.expect(403);
    assert_eq!(error["code"], "two_factor_setup_required");
    let me = ravi.get("/api/auth/me").await.expect(200);
    assert_eq!(me["must_set_up_two_factor"], true);

    let enrolled = enrol(&app, &mut ravi).await;
    ravi.get("/api/modules").await.expect(200);
    let error = ravi
        .post(
            "/api/two-factor/turn-off",
            json!({ "password": PASSWORD, "code": code_now(&enrolled.secret) }),
        )
        .await
        .expect(403);
    assert_eq!(error["code"], "forbidden");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_role_editors_choose_and_only_admins_for_admin(pool: PgPool) {
    let app = TestApp::new(pool);
    app.admin().await;
    let staff = app.role_id("Staff").await;
    let admin_role = app.role_id("Admin").await;
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["roles.view"])
        .await;
    let mut editor = app
        .signed_in_with("editor@example.com", &["roles.view", "roles.edit"])
        .await;
    let required = json!({ "is_required": true });

    viewer
        .put(&format!("/api/roles/{staff}/two-factor"), required.clone())
        .await
        .expect(403);
    editor
        .put(&format!("/api/roles/{admin_role}/two-factor"), required)
        .await
        .expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_administrator_can_reset_it_after_a_lost_phone(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id: Uuid = app
        .add_user("ravi@example.com", app.role_id("Staff").await)
        .await;
    let mut ravi = app.logged_in("ravi@example.com").await;
    enrol(&app, &mut ravi).await;
    let path = format!("/api/users/{id}/reset-two-factor");

    let mut manager = app
        .signed_in_with("manager@example.com", &["users.view", "users.edit"])
        .await;
    manager.post(&path, Value::Null).await.expect(403);

    let user = admin.get(&format!("/api/users/{id}")).await.expect(200);
    assert_eq!(user["two_factor_enabled"], true);
    admin.post(&path, Value::Null).await.expect(204);
    ravi.get("/api/auth/me").await.expect(401);
    let (_, code_needed) = enter_password(&app, "ravi@example.com").await;
    assert!(!code_needed);
    admin.post(&path, Value::Null).await.expect(409);

    let own = format!(
        "/api/users/{}/reset-two-factor",
        admin.get("/api/auth/me").await.expect(200)["id"]
            .as_str()
            .unwrap()
    );
    admin.post(&own, Value::Null).await.expect(403);
}
