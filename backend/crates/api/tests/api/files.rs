//! Uploaded files.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_link, add_location, add_project, id_of, option_id};

const PDF: &[u8] = b"%PDF-1.7 a bill";

/// Where to upload a file with this name for this audience.
fn upload_path(kind: &str, owner: Uuid, name: &str, audience: &str) -> String {
    format!("/api/files?owner_kind={kind}&owner_id={owner}&name={name}&audience={audience}")
}

async fn upload(client: &mut TestClient, location: Uuid, name: &str, audience: &str) -> Uuid {
    let path = upload_path("location", location, name, audience);
    id_of(&client.post_file(&path, PDF.to_vec()).await.expect(201))
}

/// Names of the files of a location, newest first.
async fn names(client: &mut TestClient, location: Uuid) -> Vec<String> {
    let path = format!("/api/files?owner_kind=location&owner_id={location}");
    let files = client.get(&path).await.expect(200);
    let files = files.as_array().unwrap().iter();
    files
        .map(|file| file["name"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_file_is_uploaded_opened_changed_and_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let link = add_link(&mut admin, location, "Primary").await;
    let type_id = option_id(&mut admin, "file_type", "ISP invoice").await;

    let path = upload_path("link", link, "January%20bill.pdf", "staff");
    let path = format!("{path}&type_id={type_id}");
    let file = admin.post_file(&path, PDF.to_vec()).await.expect(201);
    assert_eq!(file["name"], "January bill.pdf");
    assert_eq!(file["type_name"], "ISP invoice");
    assert_eq!(file["size_bytes"], PDF.len());
    assert_eq!(file["uploaded_by_name"], "Test Person");

    let id = id_of(&file);
    let opened = admin.get(&format!("/api/files/{id}/content")).await;
    assert_eq!((opened.status, opened.bytes.as_slice()), (200, PDF));

    let mut input = json!({ "name": "February bill.pdf", "audience": "customer", "note": "Paid" });
    let path = format!("/api/files/{id}");
    let changed = admin.put(&path, input.clone()).await.expect(200);
    assert_eq!(changed["note"], "Paid");
    input["name"] = json!("February bill.html");
    let error = admin.put(&path, input).await.expect(422);
    assert!(error["fields"]["name"].is_string());

    admin.delete(&path).await.expect(204);
    admin.get(&format!("{path}/content")).await.expect(404);
    let history = format!("/api/history?entity_type=link&entity_id={link}");
    let history = admin.get(&history).await.expect(200);
    assert_eq!(history["total"], 4, "{history}");

    services::files::remove_leftovers(&app.ctx).await.unwrap();
    assert_eq!(app.files.count(), 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn content_goes_with_its_record(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let kept = add_location(&mut admin, project, "Kochi").await;
    let removed = add_location(&mut admin, project, "Chennai").await;
    upload(&mut admin, kept, "plan.pdf", "staff").await;
    upload(&mut admin, removed, "plan.pdf", "staff").await;

    admin
        .delete(&format!("/api/locations/{removed}"))
        .await
        .expect(204);
    services::files::remove_leftovers(&app.ctx).await.unwrap();
    assert_eq!(app.files.count(), 1);
    assert_eq!(names(&mut admin, kept).await, ["plan.pdf"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_harmless_files_are_accepted(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    for (name, content) in [
        ("page.html", &b"<script>alert(1)</script>"[..]),
        ("photo.jpg", b"<script>alert(1)</script>"),
        ("empty.txt", b""),
    ] {
        let path = upload_path("project", project, name, "staff");
        let error = admin.post_file(&path, content.to_vec()).await.expect(422);
        assert!(error["fields"]["file"].is_string(), "{name}: {error}");
    }
    let path = upload_path("project", project, "big.pdf", "staff");
    let big = vec![0; domain::files::MAX_FILE_BYTES + 1];
    admin.post_file(&path, big).await.expect(413);
    let role = option_id(&mut admin, "link_role", "Primary").await;
    let path = format!(
        "{}&type_id={role}",
        upload_path("project", project, "a.pdf", "staff")
    );
    let error = admin.post_file(&path, PDF.to_vec()).await.expect(422);
    assert!(error["fields"]["type_id"].is_string());
    assert_eq!(app.files.count(), 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn everyone_sees_only_files_that_are_for_them(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    let own_site = add_location(&mut admin, own, "Kochi").await;
    let other_site = add_location(&mut admin, other, "Chennai").await;
    let costs = upload(&mut admin, own_site, "bill.pdf", "costs").await;
    let staff = upload(&mut admin, own_site, "notes.pdf", "staff").await;
    let shared = upload(&mut admin, own_site, "photo.pdf", "customer").await;
    let foreign = upload(&mut admin, other_site, "photo.pdf", "customer").await;

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    let mut reader = app
        .signed_in_with("r@example.com", &["locations.view"])
        .await;
    let editor = ["locations.view", "locations.edit"];
    let mut editor = app.signed_in_with("e@example.com", &editor).await;
    let mut stranger = app.signed_in_with("s@example.com", &["links.view"]).await;

    assert_eq!(names(&mut admin, own_site).await.len(), 3);
    assert_eq!(names(&mut customer, own_site).await, ["photo.pdf"]);
    assert_eq!(
        names(&mut reader, own_site).await,
        ["photo.pdf", "notes.pdf"]
    );

    let content = |id: Uuid| format!("/api/files/{id}/content");
    assert_eq!(customer.get(&content(shared)).await.status, 200);
    for hidden in [costs, staff, foreign] {
        customer.get(&content(hidden)).await.expect(404);
    }
    assert_eq!(reader.get(&content(staff)).await.status, 200);
    reader.get(&content(costs)).await.expect(404);
    stranger.get(&content(shared)).await.expect(403);
    app.visitor().get(&content(shared)).await.expect(401);

    let list = format!("/api/files?owner_kind=location&owner_id={own_site}");
    let seen = customer.get(&list).await.expect(200);
    assert_eq!(seen[0]["uploaded_by_name"], Value::Null);

    let upload = upload_path("location", own_site, "x.pdf", "customer");
    let change = json!({ "name": "x.pdf", "audience": "customer" });
    for client in [&mut customer, &mut reader] {
        client.post_file(&upload, PDF.to_vec()).await.expect(403);
        let path = format!("/api/files/{shared}");
        client.put(&path, change.clone()).await.expect(403);
        client.delete(&path).await.expect(403);
    }
    // Someone who cannot see costs cannot open up a file about them either.
    let path = format!("/api/files/{costs}");
    editor.put(&path, change).await.expect(404);
    editor.delete(&path).await.expect(404);
    editor
        .delete(&format!("/api/files/{staff}"))
        .await
        .expect(204);
}
