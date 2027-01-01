//! Our own registrations.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, add_project, add_seller, id_of, profile_details, seller_details};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn there_is_always_one_default(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut details = seller_details();
    details["is_default"] = json!(false);
    let first = admin
        .post("/api/sellers", details.clone())
        .await
        .expect(201);
    assert_eq!(first["is_default"], true);

    details["legal_name"] = json!("RouteDesk Two");
    details["is_default"] = json!(true);
    let second = admin.post("/api/sellers", details).await.expect(201);
    let sellers = admin.get("/api/sellers").await.expect(200);
    assert_eq!(sellers[0]["id"], second["id"]);
    assert_eq!(sellers[1]["is_default"], false);

    let second = format!("/api/sellers/{}", id_of(&second));
    admin.delete(&second).await.expect(409);
    let first = format!("/api/sellers/{}", id_of(&first));
    admin.delete(&first).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn numbers_and_states_are_checked(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    for (field, wrong) in [
        ("tax_number", json!("33AAACA1234A1Z5")),
        ("tax_number", json!("32ABC")),
        ("region_code", json!(null)),
        ("invoice_prefix", json!("TOO-LONG")),
        ("credit_prefix", json!("rd")),
    ] {
        let mut details = seller_details();
        details[field] = wrong;
        let error = admin.post("/api/sellers", details).await.expect(422);
        assert!(error["fields"][field].is_string(), "{field}: {error}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_seller_in_use_stays(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let seller = add_seller(&mut admin).await;
    let project = add_project(&mut admin, "Acme").await;
    let path = format!("/api/projects/{project}/billing-profiles");
    let error = admin
        .post(&path, profile_details(json!({ "seller_id": project })))
        .await
        .expect(422);
    assert!(error["fields"]["seller_id"].is_string());
    admin
        .post(&path, profile_details(json!({ "seller_id": seller })))
        .await
        .expect(201);
    let seller = format!("/api/sellers/{seller}");
    admin.delete(&seller).await.expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_settings_editors_change_sellers(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["settings.view"])
        .await;
    viewer.get("/api/sellers").await.expect(200);
    viewer
        .post("/api/sellers", seller_details())
        .await
        .expect(403);
    let mut customer = app.customer_of("customer@example.com", &[]).await;
    customer.get("/api/sellers").await.expect(403);
}
