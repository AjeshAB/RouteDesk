//! Expenses of the office and of locations.

use chrono::Days;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_location, add_project, id_of, option_id, today};

/// Tea for the office.
async fn office(client: &mut TestClient, amount: i64) -> Value {
    json!({
        "kind": "office", "type_id": option_id(client, "office_expense_type", "Food and drinks").await,
        "spent_on": today(), "description": "Tea", "currency": "INR", "amount": amount,
        "paid_to": "Corner shop", "method": "cash",
    })
}

/// A new cable for a location.
async fn cable(client: &mut TestClient, location: Uuid, amount: i64) -> Value {
    json!({
        "kind": "location", "location_id": location,
        "type_id": option_id(client, "location_expense_type", "Cabling").await,
        "spent_on": today(), "description": "New cable", "currency": "INR", "amount": amount,
        "method": "upi", "reference": "UPI-5",
    })
}

async fn add(client: &mut TestClient, expense: Value) -> Value {
    client.post("/api/expenses", expense).await.expect(201)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn office_expenses_are_listed_and_added_up(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let tea = office(&mut admin, 10_000).await;
    let first = add(&mut admin, tea.clone()).await;
    assert_eq!(first["type_name"], "Food and drinks");
    let mut old = tea.clone();
    old["spent_on"] = json!(today() - Days::new(800));
    old["type_id"] = json!(option_id(&mut admin, "office_expense_type", "Rent").await);
    add(&mut admin, old).await;

    let list = admin.get("/api/expenses?kind=office").await.expect(200);
    assert_eq!(list["total"], 2);
    assert_eq!(list["items"][0]["id"], first["id"]);
    let summary = admin
        .get("/api/expenses/summary?kind=office")
        .await
        .expect(200);
    let total = &summary["totals"][0];
    assert_eq!(
        (&total["listed"], &total["this_month"], &total["last_month"]),
        (&json!(20_000), &json!(10_000), &json!(0))
    );
    assert_eq!(summary["types"].as_array().unwrap().len(), 2);

    let filter = format!("kind=office&from={}&search=corner", today());
    for path in ["/api/expenses?", "/api/expenses/summary?"] {
        let answer = admin.get(&format!("{path}{filter}")).await.expect(200);
        if path.contains("summary") {
            assert_eq!(answer["totals"][0]["listed"], 10_000);
        } else {
            assert_eq!(answer["total"], 1);
        }
    }

    let path = format!("/api/expenses/{}", id_of(&first));
    let mut changed = tea.clone();
    changed["amount"] = json!(12_000);
    let after = admin.put(&path, changed.clone()).await.expect(200);
    assert_eq!(after["amount"], 12_000);
    // An expense cannot move to the other kind, which other people may see.
    changed["kind"] = json!("location");
    assert!(admin.put(&path, changed).await.status >= 400);
    let history = format!(
        "/api/history?entity_type=expense&entity_id={}",
        id_of(&first)
    );
    assert_eq!(admin.get(&history).await.expect(200)["total"], 2);

    let upload = format!(
        "/api/files?owner_kind=expense&owner_id={}&name=receipt.pdf&audience=customer",
        id_of(&first)
    );
    let file = admin.post_file(&upload, b"%PDF-1.7 tea".to_vec()).await;
    assert_eq!(file.expect(201)["audience"], "staff");
    assert_eq!(admin.get(&path).await.expect(200)["file_count"], 1);
    admin.delete(&path).await.expect(204);
    admin.get(&path).await.expect(404);
    services::files::remove_leftovers(&app.ctx).await.unwrap();
    assert_eq!(app.files.count(), 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn expenses_of_a_location_belong_to_its_project(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let acme = add_project(&mut admin, "Acme").await;
    let other = add_project(&mut admin, "Other").await;
    let kochi = add_location(&mut admin, acme, "Kochi").await;
    let chennai = add_location(&mut admin, other, "Chennai").await;
    for (location, amount) in [(kochi, 5_000), (chennai, 7_000)] {
        let expense = cable(&mut admin, location, amount).await;
        add(&mut admin, expense).await;
    }
    let mine = admin
        .get(&format!("/api/expenses?kind=location&project_id={acme}"))
        .await
        .expect(200);
    assert_eq!(mine["total"], 1);
    assert_eq!(mine["items"][0]["project_name"], "Acme");
    let found = admin
        .get("/api/expenses?kind=location&search=chennai")
        .await
        .expect(200);
    assert_eq!(found["items"][0]["amount"], 7_000);

    let error = admin.delete(&format!("/api/locations/{kochi}")).await;
    let error = error.expect(409);
    assert!(error["message"].as_str().unwrap().contains("expenses"));

    let mut wrong = cable(&mut admin, kochi, 0).await;
    wrong["location_id"] = Value::Null;
    let error = admin.post("/api/expenses", wrong).await.expect(422);
    assert!(error["fields"]["location_id"].is_string());
    assert!(error["fields"]["amount"].is_string());
    // Types of office expenses are another list.
    let mut mixed = cable(&mut admin, kochi, 1).await;
    mixed["type_id"] = office(&mut admin, 1).await["type_id"].clone();
    let error = admin.post("/api/expenses", mixed).await.expect(422);
    assert!(error["fields"]["type_id"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_kind_has_its_own_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let acme = add_project(&mut admin, "Acme").await;
    let kochi = add_location(&mut admin, acme, "Kochi").await;
    let tea = office(&mut admin, 100).await;
    let wire = cable(&mut admin, kochi, 100).await;
    let secret = id_of(&add(&mut admin, tea.clone()).await);
    let visible = id_of(&add(&mut admin, wire.clone()).await);

    let mut field = app
        .signed_in_with(
            "field@example.com",
            &["location_expenses.view", "location_expenses.create"],
        )
        .await;
    field.get("/api/expenses?kind=location").await.expect(200);
    field
        .get(&format!("/api/expenses/{visible}"))
        .await
        .expect(200);
    field.post("/api/expenses", wire.clone()).await.expect(201);
    field
        .put(&format!("/api/expenses/{visible}"), wire.clone())
        .await
        .expect(403);
    field
        .delete(&format!("/api/expenses/{visible}"))
        .await
        .expect(403);

    let mut customer = app.customer_of("c@example.com", &[acme]).await;
    for client in [&mut field, &mut customer] {
        client.get("/api/expenses?kind=office").await.expect(403);
        let summary = client.get("/api/expenses/summary?kind=office").await;
        summary.expect(403);
        let one = format!("/api/expenses/{secret}");
        assert!([403, 404].contains(&client.get(&one).await.status));
        assert!([403, 404].contains(&client.put(&one, tea.clone()).await.status));
        assert!([403, 404].contains(&client.delete(&one).await.status));
        client.post("/api/expenses", tea.clone()).await.expect(403);
        let history = format!("/api/history?entity_type=expense&entity_id={secret}");
        assert!([403, 404].contains(&client.get(&history).await.status));
        let files = format!("/api/files?owner_kind=expense&owner_id={secret}");
        assert!([403, 404].contains(&client.get(&files).await.status));
    }
    customer
        .get("/api/expenses?kind=location")
        .await
        .expect(403);
}
