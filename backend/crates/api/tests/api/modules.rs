//! The module list and answers for wrong addresses.

use sqlx::PgPool;

use crate::support::TestApp;

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn modules_are_listed_for_signed_in_people_only(pool: PgPool) {
    let app = TestApp::new(pool);
    app.visitor().get("/api/modules").await.expect(401);
    let modules = app.admin().await.get("/api/modules").await.expect(200);
    assert_eq!(modules[0]["key"], "dashboard");
    assert_eq!(modules[0]["actions"][0]["permission"], "dashboard.view");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn mistakes_are_reported_in_the_usual_shape(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let missing = admin.get("/api/nothing-here").await.expect(404);
    assert_eq!(missing["code"], "not_found");
    let bad_id = admin.get("/api/users/not-an-id").await.expect(400);
    assert_eq!(bad_id["code"], "bad_request");
}
