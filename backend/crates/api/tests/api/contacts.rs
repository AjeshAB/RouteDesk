//! Contacts of every kind of record.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, add_link, add_location, add_project, id_of};

fn contact(kind: &str, id: Uuid) -> Value {
    json!({
        "owner": { "kind": kind, "id": id },
        "contact": { "name": "Ravi", "phone": "+91 98470 12345", "notes": "Prefers calls" },
    })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn every_record_has_its_own_contacts(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let isp = id_of(&admin.get("/api/isps").await.expect(200)[0]);

    for (kind, id) in [
        ("project", project),
        ("location", location),
        ("link", link),
        ("isp", isp),
    ] {
        admin
            .post("/api/contacts", contact(kind, id))
            .await
            .expect(201);
        let path = format!("/api/contacts?owner_kind={kind}&owner_id={id}");
        let list = admin.get(&path).await.expect(200);
        assert_eq!(list.as_array().unwrap().len(), 1, "{kind}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn contacts_follow_the_access_to_their_record(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    let created = admin
        .post("/api/contacts", contact("project", own))
        .await
        .expect(201);
    let path = format!("/api/contacts/{}", id_of(&created));
    let list = |id| format!("/api/contacts?owner_kind=project&owner_id={id}");

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    let seen = customer.get(&list(own)).await.expect(200);
    assert_eq!(seen[0]["name"], "Ravi");
    assert_eq!(seen[0]["notes"], Value::Null);
    customer.get(&list(other)).await.expect(404);
    customer.delete(&path).await.expect(403);

    // Being allowed to edit links says nothing about projects.
    let mut editor = app
        .signed_in_with("e@example.com", &["links.edit", "projects.view"])
        .await;
    editor
        .put(&path, json!({ "name": "Someone" }))
        .await
        .expect(403);
    admin
        .put(&path, json!({ "name": "Asha", "email": "nope" }))
        .await
        .expect(422);
    admin
        .put(&path, json!({ "name": "Asha" }))
        .await
        .expect(200);
    admin.delete(&path).await.expect(204);
}
