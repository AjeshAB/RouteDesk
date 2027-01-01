//! What ISPs cost, and paying them.

use chrono::Days;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{BilledProject, TestClient, add_billed_project, add_charge, quarterly, today};

/// Adds what we pay for a link since `days_ago`, every month in advance.
pub async fn add_cost(client: &mut TestClient, link: Uuid, kind: &str, days_ago: u64) -> Uuid {
    let mut cost = quarterly(client, kind, 100_000).await;
    cost["side"] = json!("isp");
    cost["cycle"]["bill_every"] = json!(1);
    cost["starts_on"] = json!(today() - Days::new(days_ago));
    add_charge(client, link, cost).await
}

/// A live Jio link with a plan and a static IP that cost ₹1,000 a month each, both
/// due since `days_ago`.
pub async fn linked_costs(pool: &PgPool, admin: &mut TestClient, days_ago: u64) -> BilledProject {
    let acme = add_billed_project(pool, admin, "Acme", "KL", json!({})).await;
    sqlx::query("UPDATE links SET live_on = $2 WHERE id = $1")
        .bind(acme.link)
        .bind(today() - Days::new(days_ago))
        .execute(pool)
        .await
        .unwrap();
    add_cost(admin, acme.link, "Internet plan", days_ago).await;
    add_cost(admin, acme.link, "Static IP", days_ago).await;
    acme
}

/// What is due, with the filter of the address.
pub async fn isp_dues(client: &mut TestClient, filter: &str) -> Value {
    let path = format!("/api/isp-dues?{filter}");
    client.get(&path).await.expect(200)
}

/// A payment for these lines of the list of what is due.
pub fn payment_for(dues: &[&Value]) -> Value {
    let lines: Vec<Value> = dues
        .iter()
        .map(|due| {
            json!({
                "charge_id": due["charge_id"], "period_start": due["period_start"],
                "period_end": due["period_end"], "net": due["net"], "tax": due["tax"],
            })
        })
        .collect();
    json!({
        "isp_id": dues[0]["isp_id"], "paid_on": today(), "method": "bank_transfer",
        "reference": "UTR-77", "bill_number": "JIO-1", "billed_on": today(), "lines": lines,
    })
}

/// Records a payment for these lines.
pub async fn pay_isp(client: &mut TestClient, dues: &[&Value]) -> Value {
    let body = payment_for(dues);
    client.post("/api/isp-payments", body).await.expect(201)
}
