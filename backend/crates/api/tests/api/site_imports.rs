//! Importing locations and links from a spreadsheet.

use rust_xlsxwriter::Workbook;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_location, add_project};

/// Everything that a person needs to import.
const PERMISSIONS: [&str; 6] = [
    "locations.create",
    "links.create",
    "locations.view",
    "links.view",
    "projects.view",
    "isps.view",
];

/// A spreadsheet of texts.
fn file(rows: &[&[&str]]) -> Vec<u8> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    for (row, cells) in (0..).zip(rows) {
        for (column, cell) in (0..).zip(*cells) {
            sheet.write(row, column, *cell).unwrap();
        }
    }
    workbook.save_to_buffer().unwrap()
}

async fn preview(client: &mut TestClient, project: Uuid, file: Vec<u8>) -> Value {
    let path = format!("/api/projects/{project}/site-import/preview");
    client.post_file(&path, file).await.expect(200)
}

async fn location_count(client: &mut TestClient) -> Value {
    client.get("/api/locations").await.expect(200)["total"].clone()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_file_is_checked_and_then_imported(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    add_location(&mut admin, project, "Kochi").await;
    let file = file(&[
        &[
            "Location name",
            "Location type",
            "State",
            "ISP",
            "Link role",
            "Circuit ID",
            "Live since",
        ],
        &[
            "Aluva",
            "Branch",
            "Kerala",
            "Jio",
            "Primary",
            "J-1",
            "01/12/2026",
        ],
        &["Aluva", "", "", "Airtel", "Secondary", "A-1"],
        &["Kochi", "", "", "Jio", "", "J-2"],
    ]);

    let checked = preview(&mut admin, project, file.clone()).await;
    assert_eq!(checked["problems"], json!([]));
    assert_eq!(checked["counts"], json!({ "locations": 1, "links": 3 }));
    assert_eq!(checked["rows"][1]["location"], "same_file");
    assert_eq!(location_count(&mut admin).await, 1);

    let path = format!("/api/projects/{project}/site-import");
    let counts = admin.post_file(&path, file.clone()).await.expect(201);
    assert_eq!(counts, checked["counts"]);
    let found = admin.get("/api/locations?search=aluva").await.expect(200);
    let aluva = &found["items"][0];
    assert_eq!(aluva["type_name"], "Branch");
    assert_eq!(aluva["region_name"], "Kerala");
    assert_eq!(aluva["link_count"], 2);
    let links = admin.get("/api/links?search=j-1").await.expect(200);
    assert_eq!(links["items"][0]["stage"], "live");
    assert_eq!(links["items"][0]["live_on"], "2026-12-01");
    let history = format!(
        "/api/history?entity_type=location&entity_id={}",
        aluva["id"].as_str().unwrap()
    );
    let history = admin.get(&history).await.expect(200);
    assert_eq!(history["items"][0]["action"], "created");

    // The same file again would add everything twice.
    let checked = preview(&mut admin, project, file.clone()).await;
    assert_eq!(checked["problem_count"], 3);
    admin.post_file(&path, file).await.expect(409);
    assert_eq!(location_count(&mut admin).await, 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_file_with_a_mistake_adds_nothing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let file = file(&[
        &["Location name", "State", "Remark"],
        &["Aluva", "Kerala"],
        &["Mysuru", "Karnatka"],
    ]);
    let checked = preview(&mut admin, project, file.clone()).await;
    assert_eq!(checked["problems"][0]["row"], 3);
    assert_eq!(checked["problems"][0]["column"], "State");
    assert_eq!(checked["ignored_columns"], json!(["Remark"]));
    let path = format!("/api/projects/{project}/site-import");
    admin.post_file(&path, file).await.expect(409);
    assert_eq!(location_count(&mut admin).await, 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_template_has_the_fields_of_this_moment(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let field = json!({
        "record": "link", "type": "text",
        "field": {
            "label": "Gate code", "group_key": "extra", "is_internal": true,
            "rule": { "is_shown": true, "required_from": null },
        },
    });
    admin.post("/api/custom-fields", field).await.expect(201);
    let template = admin
        .get(&format!("/api/projects/{project}/site-import/template"))
        .await;
    assert_eq!(template.status, 200);

    // Its headers are understood, and only the rows are missing.
    let path = format!("/api/projects/{project}/site-import/preview");
    let error = admin.post_file(&path, template.bytes).await.expect(422);
    let message = error["fields"]["file"].as_str().unwrap();
    assert!(message.contains("no locations"), "{message}");

    let filled = file(&[
        &["Location name", "ISP", "Gate code"],
        &["Aluva", "Jio", "0042"],
    ]);
    let checked = preview(&mut admin, project, filled).await;
    assert_eq!(checked["problems"], json!([]));
    assert_eq!(checked["ignored_columns"], json!([]));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn access_to_imports_is_limited(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let valid = file(&[&["Location name"], &["Aluva"]]);
    let path = format!("/api/projects/{project}/site-import");

    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let mut reader = app.signed_in_with("r@example.com", &PERMISSIONS[1..]).await;
    for client in [&mut customer, &mut reader] {
        client.get(&format!("{path}/template")).await.expect(403);
        for path in [path.clone(), format!("{path}/preview")] {
            client.post_file(&path, valid.clone()).await.expect(403);
        }
    }
    app.visitor()
        .post_file(&path, valid.clone())
        .await
        .expect(401);

    let mut importer = app.signed_in_with("i@example.com", &PERMISSIONS).await;
    let unknown = format!("/api/projects/{}/site-import", Uuid::nil());
    importer
        .post_file(&unknown, valid.clone())
        .await
        .expect(404);
    importer
        .post_file(&path, vec![0; 3 * 1024 * 1024])
        .await
        .expect(413);
    importer.post_file(&path, valid).await.expect(201);
}
