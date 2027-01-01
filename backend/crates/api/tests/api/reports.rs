//! Reports about income and costs.

use chrono::Days;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    BilledProject, TestApp, TestClient, add_billed_project, add_charge, add_example_charges,
    add_seller, id_of, option_id, quarterly, run_billing, today,
};

/// A customer with an issued invoice of ₹8,500 before tax, a payment of ₹1,000 and
/// another of ₹1,000 that is still due to the ISP, ₹50 for a cable and ₹100 of tea.
async fn ready(pool: &PgPool, admin: &mut TestClient) -> BilledProject {
    add_seller(admin).await;
    let acme = add_billed_project(pool, admin, "Acme", "KL", json!({})).await;
    add_example_charges(admin, acme.link).await;
    let invoice = run_billing(admin, acme.project).await[0];
    let issue = format!("/api/invoices/{invoice}/issue");
    admin.post(&issue, Value::Null).await.expect(200);
    for kind in ["Internet plan", "Static IP"] {
        let mut cost = quarterly(admin, kind, 100_000).await;
        cost["side"] = json!("isp");
        cost["cycle"]["bill_every"] = json!(1);
        add_charge(admin, acme.link, cost).await;
    }
    let dues = admin.get("/api/isp-dues?days=0").await.expect(200);
    let due = &dues["items"][0];
    let payment = json!({
        "isp_id": due["isp_id"], "paid_on": today(), "method": "upi",
        "lines": [{
            "charge_id": due["charge_id"], "period_start": due["period_start"],
            "period_end": due["period_end"], "net": due["net"], "tax": due["tax"],
        }],
    });
    admin.post("/api/isp-payments", payment).await.expect(201);
    let cabling = option_id(admin, "location_expense_type", "Cabling").await;
    let food = option_id(admin, "office_expense_type", "Food and drinks").await;
    for expense in [
        json!({
            "kind": "location", "location_id": due["location_id"], "type_id": cabling,
            "amount": 5_000, "description": "Cable", "spent_on": today(), "currency": "INR",
            "method": "cash",
        }),
        json!({
            "kind": "office", "type_id": food, "amount": 10_000, "description": "Tea",
            "spent_on": today(), "currency": "INR", "method": "cash",
        }),
    ] {
        admin.post("/api/expenses", expense).await.expect(201);
    }
    acme
}

async fn report(client: &mut TestClient, query: &str) -> Value {
    let path = format!("/api/reports/finance?{query}");
    client.get(&path).await.expect(200)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn adds_up_what_came_in_and_what_it_cost(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin).await;
    let sums = |report: &Value| {
        let total = &report["totals"][0];
        ["income", "isp_costs", "expenses", "margin"].map(|name| total[name].as_i64().unwrap())
    };

    let all = report(&mut admin, "basis=due&group_by=project").await;
    // The invoice is due later than today, and so is no part of a report until today.
    assert_eq!(sums(&all), [850_000, 200_000, 15_000, 635_000], "{all}");
    let groups = all["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0]["label"], "Acme");
    assert_eq!(groups[0]["margin"], 645_000);

    let project = format!("basis=due&group_by=month&project_id={}", acme.project);
    assert_eq!(
        sums(&report(&mut admin, &project).await),
        [850_000, 200_000, 5_000, 645_000]
    );

    // Until the customer paid there is no income, and what we owe is no payment.
    let paid = report(&mut admin, "basis=paid&group_by=isp").await;
    assert_eq!(sums(&paid), [0, 100_000, 15_000, -115_000]);
    let live = format!(
        "basis=activation&group_by=location&from={0}&to={0}",
        today()
    );
    let live = report(&mut admin, &live).await;
    assert_eq!(live["totals"][0]["income"], 850_000);
    let started = report(&mut admin, "basis=commencement&group_by=isp").await;
    assert_eq!(started["totals"][0]["isp_costs"], 200_000);

    let yesterday = today() - Days::new(1);
    let empty = report(
        &mut admin,
        &format!("basis=due&group_by=isp&to={yesterday}"),
    )
    .await;
    assert_eq!(empty["totals"], json!([]));
    let backwards = format!(
        "/api/reports/finance?basis=due&group_by=isp&from={}&to={yesterday}",
        today()
    );
    assert!(admin.get(&backwards).await.expect(422)["fields"]["to"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn lists_and_downloads_every_entry(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin).await;
    let entries = admin
        .get("/api/reports/finance/entries?basis=due&page_size=3")
        .await
        .expect(200);
    // Three lines of the invoice, two costs and two expenses.
    assert_eq!(entries["total"], 7, "{entries}");
    assert_eq!(entries["items"].as_array().unwrap().len(), 3);

    let file = admin
        .get("/api/reports/finance/export?basis=due&group_by=project")
        .await;
    assert_eq!(file.status, 200);
    assert!(file.bytes.starts_with(b"PK"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn reports_need_their_permission(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let project = id_of(
        &admin
            .post(
                "/api/projects",
                json!({ "name": "Acme", "status": "active" }),
            )
            .await
            .expect(201),
    );
    let (sums, entries, file) = (
        "/api/reports/finance?basis=due&group_by=project",
        "/api/reports/finance/entries?basis=due",
        "/api/reports/finance/export?basis=due&group_by=project",
    );
    let mut viewer = app
        .signed_in_with("viewer@example.com", &["reports.view"])
        .await;
    viewer.get(sums).await.expect(200);
    viewer.get(entries).await.expect(200);
    viewer.get(file).await.expect(403);

    let mut nobody = app
        .signed_in_with("nobody@example.com", &["customer_invoices.view"])
        .await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    for client in [&mut nobody, &mut customer] {
        for path in [sums, entries, file] {
            client.get(path).await.expect(403);
        }
    }
}
