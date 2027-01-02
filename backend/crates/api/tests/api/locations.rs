//! Locations.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, add_link, add_location, add_project, location_details, option_id};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_location_is_found_by_city_and_site_id(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let id = add_location(&mut admin, project, "Branch 1").await;
    add_location(&mut admin, project, "Branch 2").await;
    let mut details = location_details("Branch 1");
    details["city"] = json!("Kochi");
    details["region_code"] = json!("KL");
    details["type_id"] = json!(option_id(&mut admin, "location_type", "Branch").await);
    details["details"] = json!({ "site_id": "BR-0042" });
    let stored = admin
        .put(&format!("/api/locations/{id}"), details)
        .await
        .expect(200);
    assert_eq!(stored["region_name"], "Kerala");
    assert_eq!(stored["type_name"], "Branch");
    assert_eq!(stored["details"]["site_id"], "BR-0042");

    for text in ["kochi", "br-0042"] {
        let path = format!("/api/locations?search={text}");
        assert_eq!(admin.get(&path).await.expect(200)["total"], 1, "{text}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn wrong_choices_are_explained(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let id = add_location(&mut admin, project, "Kochi").await;
    add_location(&mut admin, project, "Chennai").await;
    let role = option_id(&mut admin, "link_role", "Primary").await;

    for (field, value) in [
        ("name", json!("chennai")),
        ("region_code", json!("XX")),
        ("country_code", json!("ZZ")),
        ("latitude", json!(95)),
        ("longitude", json!(76.2)),
        // From another list.
        ("type_id", json!(role)),
    ] {
        let mut details = location_details("Kochi");
        details[field] = value;
        let error = admin
            .put(&format!("/api/locations/{id}"), details)
            .await
            .expect(422);
        assert!(error["fields"][field].is_string(), "{field}: {error}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn access_to_locations_is_limited(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    let own_site = add_location(&mut admin, own, "Kochi").await;
    let other_site = add_location(&mut admin, other, "Chennai").await;

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    let list = customer.get("/api/locations").await.expect(200);
    assert_eq!(list["total"], 1);
    let path = format!("/api/locations?project_id={other}");
    assert_eq!(customer.get(&path).await.expect(200)["total"], 0);
    customer
        .get(&format!("/api/locations/{other_site}"))
        .await
        .expect(404);

    let mut reader = app
        .signed_in_with("r@example.com", &["locations.view"])
        .await;
    let path = format!("/api/locations/{own_site}");
    for client in [&mut customer, &mut reader] {
        client.get(&path).await.expect(200);
        client
            .put(&path, location_details("Mine"))
            .await
            .expect(403);
        client.delete(&path).await.expect(403);
        let new = json!({ "project_id": own, "location": location_details("New") });
        client.post("/api/locations", new).await.expect(403);
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_location_with_links_cannot_be_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let id = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, id, "Primary").await;
    let path = format!("/api/locations/{id}");

    admin.delete(&path).await.expect(409);
    admin
        .delete(&format!("/api/links/{link}"))
        .await
        .expect(204);
    admin.delete(&path).await.expect(204);
}
