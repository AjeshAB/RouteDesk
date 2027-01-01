//! Internet providers.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, add_link, add_location, add_project, id_of};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn an_isp_in_use_cannot_be_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let jio = admin.get(&format!("/api/links/{link}")).await.expect(200)["isp_id"].clone();
    admin
        .delete(&format!("/api/isps/{}", jio.as_str().unwrap()))
        .await
        .expect(409);

    let body = json!({ "name": "Local Fibre", "is_active": true,
                       "details": { "support_phone": "0484 123456" } });
    let created = admin.post("/api/isps", body.clone()).await.expect(201);
    admin.post("/api/isps", body).await.expect(422);
    admin
        .delete(&format!("/api/isps/{}", id_of(&created)))
        .await
        .expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn isps_need_their_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut customer = app.customer_of("c@example.com", &[]).await;
    customer.get("/api/isps").await.expect(403);

    let mut reader = app.signed_in_with("r@example.com", &["isps.view"]).await;
    let first = id_of(&reader.get("/api/isps").await.expect(200)[0]);
    let path = format!("/api/isps/{first}");
    let body = json!({ "name": "X", "is_active": true });
    reader.get(&path).await.expect(200);
    reader.put(&path, body.clone()).await.expect(403);
    reader.delete(&path).await.expect(403);
    reader.post("/api/isps", body).await.expect(403);
}
