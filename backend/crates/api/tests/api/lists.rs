//! Editable lists, countries and field descriptions.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, id_of, option_id};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_administrator_can_extend_a_list(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let option = json!({ "label": "Warehouse", "position": 9, "is_active": true });
    let body = json!({ "list": "location_type", "option": option });
    let created = admin
        .post("/api/list-options", body.clone())
        .await
        .expect(201);
    admin
        .post("/api/list-options", body.clone())
        .await
        .expect(422);
    let path = format!("/api/list-options/{}", id_of(&created));
    let off = json!({ "label": "Depot", "position": 9, "is_active": false });
    admin.put(&path, off.clone()).await.expect(200);
    option_id(&mut admin, "location_type", "Depot").await;

    let mut reader = app
        .signed_in_with("r@example.com", &["settings.view"])
        .await;
    reader.post("/api/list-options", body).await.expect(403);
    reader.put(&path, off).await.expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn forms_learn_their_fields_and_states_from_the_api(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let countries = admin.get("/api/countries").await.expect(200);
    assert_eq!(countries[0]["regions"].as_array().unwrap().len(), 36);
    assert!(
        admin
            .get("/api/fields")
            .await
            .expect(200)
            .to_string()
            .contains("Internal notes")
    );

    let mut customer = app.customer_of("c@example.com", &[]).await;
    let fields = customer.get("/api/fields").await.expect(200).to_string();
    assert!(fields.contains("Plan name") && !fields.contains("Internal notes"));
    app.visitor().get("/api/fields").await.expect(401);
}
