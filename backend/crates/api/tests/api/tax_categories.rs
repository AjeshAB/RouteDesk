//! Tax categories and their rates.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{TestApp, id_of};

fn category(name: &str) -> Value {
    json!({
        "country_code": "IN", "name": name, "service_code": "998719",
        "place_rule": "customer", "is_active": true,
    })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn new_rates_leave_the_old_ones(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let path = "/api/tax-categories";
    let created = admin.post(path, category("Repairs")).await.expect(201);
    let error = admin.post(path, category("repairs")).await.expect(422);
    assert!(error["fields"]["name"].is_string());

    let rates_path = format!("{path}/{}/rates", id_of(&created));
    let set = |from: &str, rate: i32| {
        json!({
            "valid_from": from,
            "rates": [{ "situation": "other_region", "name": "IGST", "rate_bp": rate }],
        })
    };
    admin
        .put(&rates_path, set("2026-04-01", 1800))
        .await
        .expect(200);
    let changed = admin
        .put(&rates_path, set("2027-04-01", 1200))
        .await
        .expect(200);
    assert_eq!(changed["rates"][0]["rate_bp"], 1200);
    assert_eq!(changed["rates"][1]["rate_bp"], 1800);
    // The same day replaces a set.
    let changed = admin
        .put(&rates_path, set("2027-04-01", 1400))
        .await
        .expect(200);
    assert_eq!(changed["rates"].as_array().unwrap().len(), 2);

    admin
        .put(&rates_path, set("2027-04-01", 20_000))
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_settings_editors_change_tax(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut sales = app
        .signed_in_with("sales@example.com", &["charges.view", "charges.edit"])
        .await;
    let list = sales.get("/api/tax-categories").await.expect(200);
    let id = id_of(&list[0]);
    sales
        .post("/api/tax-categories", category("Repairs"))
        .await
        .expect(403);
    let rates = json!({ "valid_from": "2027-01-01", "rates": [] });
    sales
        .put(&format!("/api/tax-categories/{id}/rates"), rates)
        .await
        .expect(403);
}
