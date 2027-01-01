//! A customer who is ready to be invoiced.

use chrono::{Days, Months, NaiveDate};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{TestClient, add_link, add_project, id_of, location_details, option_id};

/// A project with a billing profile, a site and a working link.
pub struct BilledProject {
    /// The project.
    pub project: Uuid,
    /// Its billing profile.
    pub profile: Uuid,
    /// Its only link.
    pub link: Uuid,
}

/// The day on which prices of the tests start: today in India.
pub fn today() -> NaiveDate {
    (chrono::Utc::now() + chrono::TimeDelta::minutes(330)).date_naive()
}

/// The last day of `months` months that start today.
pub fn months_later(months: u32) -> NaiveDate {
    today() + Months::new(months) - Days::new(1)
}

/// What we print about ourselves. We are in Kerala.
pub fn seller_details() -> Value {
    json!({
        "legal_name": "RouteDesk Pvt Ltd", "tax_number": "32AAACA1234A1Z5",
        "address": "1 MG Road", "city": "Kochi", "country_code": "IN", "region_code": "KL",
        "invoice_prefix": "RD", "credit_prefix": "CN", "is_default": true,
    })
}

/// A customer in Kerala.
pub fn profile_details(rules: Value) -> Value {
    json!({
        "legal_name": "Acme Pvt Ltd", "address": "5 Beach Road", "country_code": "IN",
        "region_code": "KL", "rules": rules,
    })
}

/// Adds our company, once per test.
pub async fn add_seller(client: &mut TestClient) -> Uuid {
    id_of(
        &client
            .post("/api/sellers", seller_details())
            .await
            .expect(201),
    )
}

/// Adds a project whose site is in `state`, with a link that works since today.
pub async fn add_billed_project(
    pool: &PgPool,
    client: &mut TestClient,
    name: &str,
    state: &str,
    rules: Value,
) -> BilledProject {
    let project = add_project(client, name).await;
    let path = format!("/api/projects/{project}/billing-profiles");
    let profile = client.post(&path, profile_details(rules)).await.expect(201);
    let mut location = location_details("Head office");
    location["region_code"] = json!(state);
    let body = json!({ "project_id": project, "location": location });
    let location = id_of(&client.post("/api/locations", body).await.expect(201));
    let link = add_link(client, location, "Primary").await;
    // The way through the stages has tests of its own.
    sqlx::query("UPDATE links SET stage = 'live', live_on = $2 WHERE id = $1")
        .bind(link)
        .bind(today())
        .execute(pool)
        .await
        .unwrap();
    BilledProject {
        project,
        profile: id_of(&profile),
        link,
    }
}

/// A monthly price in paise that is invoiced every three months.
pub async fn quarterly(client: &mut TestClient, kind: &str, amount: i64) -> Value {
    let categories = client.get("/api/tax-categories").await.expect(200);
    let category = categories
        .as_array()
        .unwrap()
        .iter()
        .find(|category| category["name"] == "Internet service")
        .unwrap();
    json!({
        "side": "customer", "type_id": option_id(client, "charge_type", kind).await,
        "tax_category_id": category["id"], "currency": "INR", "amount": amount, "quantity": 1,
        "cycle": { "unit": "month", "price_every": 1, "bill_every": 3, "timing": "advance" },
        "starts_on": today(),
    })
}

/// Adds a charge to a link.
pub async fn add_charge(client: &mut TestClient, link: Uuid, charge: Value) -> Uuid {
    let body = json!({ "owner": { "kind": "link", "id": link }, "charge": charge });
    id_of(&client.post("/api/charges", body).await.expect(201))
}

/// Adds the prices of the example in the plan: ₹2,000 a month, a static IP
/// address for ₹500 a month, and ₹1,000 for the installation.
pub async fn add_example_charges(client: &mut TestClient, link: Uuid) {
    let plan = quarterly(client, "Internet plan", 200_000).await;
    add_charge(client, link, plan).await;
    let address = quarterly(client, "Static IP", 50_000).await;
    add_charge(client, link, address).await;
    let mut installation = quarterly(client, "Installation", 100_000).await;
    installation["cycle"]["unit"] = json!("once");
    add_charge(client, link, installation).await;
}

/// Makes the invoices that are due, and returns their ids.
pub async fn run_billing(client: &mut TestClient, project: Uuid) -> Vec<Uuid> {
    let path = format!("/api/projects/{project}/invoices");
    let run = client.post(&path, Value::Null).await.expect(200);
    assert_eq!(run["problems"], json!([]));
    run["created"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().parse().unwrap())
        .collect()
}
