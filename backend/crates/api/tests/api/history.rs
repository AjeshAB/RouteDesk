//! The history of a record.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, add_project};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn shows_what_changed_to_staff_only(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_project(&mut admin, "Acme").await;
    let body = json!({ "name": "Acme", "status": "active", "details": { "industry": "Retail" } });
    let project = format!("/api/projects/{id}");
    admin.put(&project, body.clone()).await.expect(200);
    // Saving without a change leaves no trace.
    admin.put(&project, body).await.expect(200);

    let path = format!("/api/history?entity_type=project&entity_id={id}");
    let history = admin.get(&path).await.expect(200);
    assert_eq!(history["total"], 2);
    assert_eq!(
        history["items"][0]["changes"],
        json!({ "industry": { "from": null, "to": "Retail" } })
    );

    let mut customer = app.customer_of("c@example.com", &[id]).await;
    customer.get(&path).await.expect(403);
    let mut other = app.signed_in_with("o@example.com", &["links.view"]).await;
    other.get(&path).await.expect(403);
}
