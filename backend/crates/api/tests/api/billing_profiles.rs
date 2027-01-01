//! Billing profiles and their tax numbers.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{TestApp, add_location, add_project, id_of, location_details};

fn profile(region: &str, tax_number: &str) -> Value {
    json!({
        "legal_name": "Acme Pvt Ltd", "country_code": "IN", "region_code": region,
        "tax_number": tax_number, "invoice_emails": ["bills@acme.in"],
        "details": { "billing_notes": "Call first" },
    })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tax_numbers_are_checked(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let path = format!("/api/projects/{project}/billing-profiles");

    // Wrong format, and right format but from Tamil Nadu.
    for wrong in ["32ABC", "33AAACA1234A1Z5"] {
        let error = admin.post(&path, profile("KL", wrong)).await.expect(422);
        assert!(error["fields"]["tax_number"].is_string(), "{wrong}");
    }
    let created = admin
        .post(&path, profile("KL", "32aaaca1234a1z5"))
        .await
        .expect(201);
    assert_eq!(created["tax_number"], "32AAACA1234A1Z5");
    assert_eq!(created["currency"], "INR");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_location_uses_a_profile_of_its_own_project(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let other = add_project(&mut admin, "Other").await;
    let created = admin
        .post(
            &format!("/api/projects/{project}/billing-profiles"),
            profile("KL", ""),
        )
        .await
        .expect(201);
    let id = id_of(&created);

    let mut details = location_details("Kochi");
    details["billing_profile_id"] = json!(id);
    let foreign = add_location(&mut admin, other, "Kochi").await;
    let error = admin
        .put(&format!("/api/locations/{foreign}"), details.clone())
        .await
        .expect(422);
    assert!(error["fields"]["billing_profile_id"].is_string());

    let own = add_location(&mut admin, project, "Kochi").await;
    admin
        .put(&format!("/api/locations/{own}"), details)
        .await
        .expect(200);
    let path = format!("/api/billing-profiles/{id}");
    admin.delete(&path).await.expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn profiles_follow_the_access_to_their_project(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    let path = format!("/api/projects/{own}/billing-profiles");
    let created = admin.post(&path, profile("KL", "")).await.expect(201);

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    let list = customer.get(&path).await.expect(200);
    assert_eq!(list[0]["details"], json!({}));
    customer
        .get(&format!("/api/projects/{other}/billing-profiles"))
        .await
        .expect(404);
    let one = format!("/api/billing-profiles/{}", id_of(&created));
    customer.put(&one, profile("KL", "")).await.expect(403);
    customer.delete(&one).await.expect(403);
    customer.post(&path, profile("KL", "")).await.expect(403);
}
