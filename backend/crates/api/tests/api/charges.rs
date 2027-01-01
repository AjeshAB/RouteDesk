//! Prices and costs.

use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    TestApp, add_billed_project, add_charge, add_seller, quarterly, run_billing, today,
};

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn prices_and_costs_are_seen_apart(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    let price = quarterly(&mut admin, "Internet plan", 200_000).await;
    add_charge(&mut admin, acme.link, price.clone()).await;
    let mut cost = price.clone();
    cost["side"] = json!("isp");
    cost["amount"] = json!(150_000);
    let cost_id = add_charge(&mut admin, acme.link, cost.clone()).await;

    let path = format!("/api/charges?owner_kind=link&owner_id={}", acme.link);
    let all = admin.get(&path).await.expect(200);
    assert_eq!(all["items"].as_array().unwrap().len(), 2);
    assert_eq!(
        all["monthly"],
        json!([{ "currency": "INR", "price": 200_000, "cost": 150_000 }])
    );

    let mut sales = app
        .signed_in_with(
            "sales@example.com",
            &[
                "charges.view",
                "charges.edit",
                "links.view",
                "projects.view",
            ],
        )
        .await;
    let seen = sales.get(&path).await.expect(200);
    assert_eq!(seen["items"].as_array().unwrap().len(), 1);
    assert_eq!(seen["monthly"][0]["cost"], 0);
    let history = |kind: &str| format!("/api/history?entity_type={kind}&entity_id={}", acme.link);
    sales.get(&history("price")).await.expect(200);
    sales.get(&history("cost")).await.expect(403);
    // The history of the link, which more people can read, has neither.
    let link = sales.get(&history("link")).await.expect(200);
    assert!(!link.to_string().contains("150000") && !link.to_string().contains("200000"));
    sales
        .put(&format!("/api/charges/{cost_id}"), cost.clone())
        .await
        .expect(403);
    sales
        .delete(&format!("/api/charges/{cost_id}"))
        .await
        .expect(403);
    let body = json!({ "owner": { "kind": "link", "id": acme.link }, "charge": cost });
    sales.post("/api/charges", body).await.expect(403);

    let mut customer = app
        .customer_of("customer@example.com", &[acme.project])
        .await;
    customer.get(&path).await.expect(403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn prices_are_checked(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    let price = quarterly(&mut admin, "Internet plan", 200_000).await;
    for (field, wrong) in [
        ("tax_category_id", json!(null)),
        ("amount", json!(-1)),
        ("quantity", json!(0)),
        ("currency", json!("rupees")),
        ("ends_on", json!("2020-01-01")),
        ("type_id", json!(acme.link)),
    ] {
        let mut body = price.clone();
        body[field] = wrong;
        let body = json!({ "owner": { "kind": "link", "id": acme.link }, "charge": body });
        let error = admin.post("/api/charges", body).await.expect(422);
        assert!(error["fields"][field].is_string(), "{field}: {error}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn what_was_invoiced_keeps_its_records(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_seller(&mut admin).await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    let mut price = quarterly(&mut admin, "Internet plan", 200_000).await;
    let id = add_charge(&mut admin, acme.link, price.clone()).await;
    assert_eq!(run_billing(&mut admin, acme.project).await.len(), 1);

    let path = format!("/api/charges/{id}");
    admin.delete(&path).await.expect(409);
    admin
        .delete(&format!("/api/links/{}", acme.link))
        .await
        .expect(409);
    admin
        .delete(&format!("/api/billing-profiles/{}", acme.profile))
        .await
        .expect(409);
    price["starts_on"] = json!("2020-01-01");
    admin.put(&path, price.clone()).await.expect(422);
    // A new price is fine. It counts from the next invoice on.
    price["starts_on"] = json!(today());
    price["amount"] = json!(250_000);
    let changed = admin.put(&path, price).await.expect(200);
    assert_eq!(changed["amount"], 250_000);
    assert!(changed["billed_until"].is_string());
}
