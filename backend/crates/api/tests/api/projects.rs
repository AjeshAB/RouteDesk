//! Projects, and which of them a customer can see.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{TestApp, add_location, add_project, id_of};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_project_needs_only_a_name(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = admin
        .post(
            "/api/projects",
            json!({ "name": " Acme ", "status": "active" }),
        )
        .await
        .expect(201);
    assert_eq!(project["name"], "Acme");
    assert_eq!(project["code"], "P-0001");

    let taken = admin
        .post(
            "/api/projects",
            json!({ "name": "ACME", "status": "active" }),
        )
        .await
        .expect(422);
    assert!(taken["fields"]["name"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn details_are_stored_and_checked(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let path = format!("/api/projects/{}", add_project(&mut admin, "Acme").await);

    let wrong = json!({ "name": "Acme", "status": "active", "details": { "start_date": "soon" } });
    let error = admin.put(&path, wrong).await.expect(422);
    assert!(error["fields"]["start_date"].is_string());

    let right = json!({
        "name": "Acme", "status": "on_hold",
        "details": { "start_date": "2027-01-01", "industry": "Retail", "website": "" },
    });
    admin.put(&path, right).await.expect(200);
    let stored = admin.get(&path).await.expect(200);
    assert_eq!(stored["status"], "on_hold");
    assert_eq!(
        stored["details"],
        json!({ "start_date": "2027-01-01", "industry": "Retail" })
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_see_only_their_own_projects(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let own = add_project(&mut admin, "Own").await;
    let other = add_project(&mut admin, "Other").await;
    admin
        .put(
            &format!("/api/projects/{own}"),
            json!({ "name": "Own", "status": "active",
                    "details": { "notes": "Pays late", "industry": "Retail" } }),
        )
        .await
        .expect(200);

    let mut customer = app.customer_of("c@example.com", &[own]).await;
    let list = customer.get("/api/projects").await.expect(200);
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["name"], "Own");
    // Internal notes stay internal.
    assert_eq!(list["items"][0]["details"], json!({ "industry": "Retail" }));

    customer
        .get(&format!("/api/projects/{other}"))
        .await
        .expect(404);
    customer
        .put(
            &format!("/api/projects/{own}"),
            json!({ "name": "Mine", "status": "active" }),
        )
        .await
        .expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn projects_are_linked_to_customer_logins_only(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let user = |email: &str, role| {
        json!({ "email": email, "full_name": "Asha", "is_active": true,
                "role_ids": [role], "project_ids": [project] })
    };
    let staff = app.role_id("Staff").await;
    let customer = app.role_id("Customer").await;

    let error = admin
        .post("/api/users", user("s@example.com", staff))
        .await
        .expect(422);
    assert!(error["fields"]["project_ids"].is_string());
    let created = admin
        .post("/api/users", user("c@example.com", customer))
        .await
        .expect(201);
    assert_eq!(created["user"]["projects"][0]["name"], "Acme");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_project_with_locations_cannot_be_removed(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let used = add_project(&mut admin, "Used").await;
    add_location(&mut admin, used, "Kochi").await;
    let empty = add_project(&mut admin, "Empty").await;

    admin
        .delete(&format!("/api/projects/{used}"))
        .await
        .expect(409);
    admin
        .delete(&format!("/api/projects/{empty}"))
        .await
        .expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn projects_need_their_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let id = add_project(&mut admin, "Acme").await;
    let body = json!({ "name": "New", "status": "active" });

    let mut nobody = app.signed_in_with("n@example.com", &["users.view"]).await;
    nobody.get("/api/projects").await.expect(403);

    let mut reader = app
        .signed_in_with("r@example.com", &["projects.view"])
        .await;
    let found = reader.get("/api/projects?search=p-00").await.expect(200);
    assert_eq!(id_of(&found["items"][0]), id);
    reader.post("/api/projects", body.clone()).await.expect(403);
    reader
        .put(&format!("/api/projects/{id}"), body)
        .await
        .expect(403);
    reader
        .delete(&format!("/api/projects/{id}"))
        .await
        .expect(403);
}
