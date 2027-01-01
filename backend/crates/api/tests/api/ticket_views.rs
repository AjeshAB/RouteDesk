//! Saved views of tickets.

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{TestApp, id_of};

fn view(name: &str, is_shared: bool) -> Value {
    let query = json!({
        "conditions": [{ "field": "assignees", "operator": "is_any_of", "values": ["me"] }],
    });
    json!({
        "name": name, "is_shared": is_shared,
        "settings": { "layout": "board", "query": query, "columns": ["status"] },
    })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn everyone_starts_with_working_views(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut reader = app.signed_in_with("r@example.com", &["tickets.view"]).await;
    let views = reader.get("/api/ticket-views").await.expect(200);
    let views = views.as_array().unwrap();
    assert_eq!(views[0]["name"], "Not done");
    assert_eq!(views.len(), 9);
    let fields = reader.get("/api/ticket-fields").await.expect(200);
    let is_known = |key: &Value| {
        let mut fields = fields.as_array().unwrap().iter();
        fields.any(|field| field["key"] == *key)
    };
    for view in views {
        let query = json!({ "query": view["settings"]["query"] });
        reader.post("/api/tickets/search", query).await.expect(200);
        for list in ["columns", "card_fields"] {
            assert!(
                view["settings"][list]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(is_known)
            );
        }
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn private_views_stay_private(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut one = app.signed_in_with("a@example.com", &["tickets.view"]).await;
    let mut other = app.signed_in_with("b@example.com", &["tickets.view"]).await;
    let path = "/api/ticket-views";
    one.post(path, view("Everyone", true)).await.expect(403);
    let mut wrong = view("Wrong", false);
    wrong["settings"]["columns"] = json!(["password"]);
    one.post(path, wrong).await.expect(422);
    let id = id_of(&one.post(path, view(" Mine ", false)).await.expect(201));
    let item = format!("{path}/{id}");

    let pin = json!({ "is_pinned": true });
    let pin_path = format!("{item}/pin");
    one.put(&pin_path, pin.clone()).await.expect(204);
    let views = one.get(path).await.expect(200);
    assert_eq!(views[9]["name"], "Mine");
    assert_eq!(views[9]["is_pinned"], true);

    assert_eq!(
        other.get(path).await.expect(200).as_array().unwrap().len(),
        9
    );
    other.put(&pin_path, pin).await.expect(404);
    other.put(&item, view("Stolen", false)).await.expect(404);
    other.delete(&item).await.expect(404);
    one.put(&item, view("Renamed", false)).await.expect(200);
    one.delete(&item).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn shared_views_need_the_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let permissions = ["tickets.view", "tickets.share_views"];
    let mut lead = app.signed_in_with("l@example.com", &permissions).await;
    let mut reader = app.signed_in_with("r@example.com", &["tickets.view"]).await;
    let path = "/api/ticket-views";
    let views = lead.get(path).await.expect(200);
    let first = format!("{path}/{}", id_of(&views[0]));
    reader.put(&first, view("Changed", true)).await.expect(403);
    reader.delete(&first).await.expect(403);
    lead.put(&first, view("Changed", true)).await.expect(200);
    // A view without a maker would be gone for everyone.
    lead.put(&first, view("Changed", false)).await.expect(409);

    let id = id_of(&lead.post(path, view("Ours", true)).await.expect(201));
    assert_eq!(
        reader.get(path).await.expect(200).as_array().unwrap().len(),
        10
    );
    let item = format!("{path}/{id}");
    lead.put(&item, view("Mine again", false)).await.expect(200);
    lead.delete(&item).await.expect(204);

    for view in views.as_array().unwrap().iter().skip(1) {
        lead.delete(&format!("{path}/{}", id_of(view)))
            .await
            .expect(204);
    }
    lead.delete(&first).await.expect(409);
}
