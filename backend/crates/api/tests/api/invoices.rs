//! Invoices, credit notes and payments.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    BilledProject, TestApp, TestClient, add_billed_project, add_example_charges, add_seller, id_of,
    months_later, profile_details, run_billing, seller_details, today,
};

/// A customer in `state` with the example prices, and our company.
async fn ready(pool: &PgPool, admin: &mut TestClient, state: &str, rules: Value) -> BilledProject {
    add_seller(admin).await;
    let acme = add_billed_project(pool, admin, "Acme", state, rules).await;
    add_example_charges(admin, acme.link).await;
    acme
}

/// Makes the invoice of the example and issues it.
async fn issued(admin: &mut TestClient, project: Uuid) -> Value {
    let id = run_billing(admin, project).await[0];
    let path = format!("/api/invoices/{id}/issue");
    admin.post(&path, Value::Null).await.expect(200)
}

fn path_of(invoice: &Value) -> String {
    format!("/api/invoices/{}", id_of(invoice))
}

fn payment(amount: i64, withheld: i64) -> Value {
    json!({
        "paid_on": today(), "method": "upi", "reference": "UPI-1", "amount": amount,
        "withheld": withheld, "note": "Called first",
    })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_example_comes_to_10030_rupees(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_seller(&mut admin).await;
    for (name, state, taxes) in [
        ("Near", "KL", vec!["CGST", "SGST"]),
        ("Far", "TN", vec!["IGST"]),
    ] {
        let project = add_billed_project(&pool, &mut admin, name, state, json!({})).await;
        add_example_charges(&mut admin, project.link).await;
        let invoice = issued(&mut admin, project.project).await;
        assert_eq!(
            (&invoice["net"], &invoice["tax"], &invoice["total"]),
            (&json!(850_000), &json!(153_000), &json!(1_003_000))
        );
        let names: Vec<&str> = invoice["lines"][0]["taxes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tax| tax["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, taxes);
        assert_eq!(invoice["lines"][0]["period_end"], json!(months_later(3)));
        assert_eq!(invoice["lines"][0]["quantity_milli"], 3000);
        assert_eq!(invoice["status"], "unpaid");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_timer_bills_once_and_leaves_no_gap(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let rules = json!({ "is_auto_issue": true });
    ready(&pool, &mut admin, "KL", rules.clone()).await;
    let other = add_billed_project(&pool, &mut admin, "Other", "KL", rules).await;
    add_example_charges(&mut admin, other.link).await;

    services::invoices::run_all_billing(&app.ctx).await.unwrap();
    services::invoices::run_all_billing(&app.ctx).await.unwrap();

    let list = admin.get("/api/invoices").await.expect(200);
    let mut numbers: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|invoice| invoice["number"].as_str().unwrap())
        .collect();
    numbers.sort_unstable();
    assert_eq!(numbers.len(), 2);
    assert!(numbers[0].starts_with("RD/") && numbers[0].ends_with("/00001"));
    assert!(numbers[1].ends_with("/00002"));

    // Nobody pressed a button, and the history says so.
    let id = id_of(&list["items"][0]);
    let history = admin
        .get(&format!("/api/history?entity_type=invoice&entity_id={id}"))
        .await
        .expect(200);
    assert_eq!(history["items"][0]["actor_name"], Value::Null);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn two_people_cannot_bill_the_same_period(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let mut second = app.logged_in("admin@example.com").await;
    let (one, two) = tokio::join!(
        run_billing(&mut admin, acme.project),
        run_billing(&mut second, acme.project)
    );
    assert_eq!(one.len() + two.len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_draft_can_go_but_an_invoice_stays(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let draft = run_billing(&mut admin, acme.project).await[0];
    admin
        .delete(&format!("/api/invoices/{draft}"))
        .await
        .expect(204);

    let invoice = issued(&mut admin, acme.project).await;
    // The draft that was thrown away had no number yet.
    assert!(invoice["number"].as_str().unwrap().ends_with("/00001"));
    admin.delete(&path_of(&invoice)).await.expect(409);
    let again = format!("{}/issue", path_of(&invoice));
    admin.post(&again, Value::Null).await.expect(409);

    // Our new name is for new invoices only.
    let sellers = admin.get("/api/sellers").await.expect(200);
    let mut details = seller_details();
    details["legal_name"] = json!("New Name Ltd");
    let seller = format!("/api/sellers/{}", id_of(&sellers[0]));
    admin.put(&seller, details).await.expect(200);
    let same = admin.get(&path_of(&invoice)).await.expect(200);
    assert_eq!(same["seller"]["name"], "RouteDesk Pvt Ltd");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn payments_settle_an_invoice(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let invoice = issued(&mut admin, acme.project).await;
    let path = format!("{}/payments", path_of(&invoice));

    let too_much = admin.post(&path, payment(1_003_001, 0)).await.expect(422);
    assert!(too_much["fields"]["amount"].is_string());
    let part = admin.post(&path, payment(3_000, 0)).await.expect(201);
    assert_eq!(part["status"], "part_paid");
    // The customer kept ₹850 of income tax.
    let paid = admin
        .post(&path, payment(915_000, 85_000))
        .await
        .expect(201);
    assert_eq!(
        (&paid["status"], &paid["open"]),
        (&json!("paid"), &json!(0))
    );

    let list = admin.get("/api/invoices?status=paid").await.expect(200);
    assert_eq!(list["total"], 1);
    let wrong = format!("/api/payments/{}", id_of(&paid["payments"][0]));
    admin.delete(&wrong).await.expect(204);
    let list = admin.get("/api/invoices?status=paid").await.expect(200);
    assert_eq!(list["total"], 0);

    sqlx::query("UPDATE invoices SET due_on = due_on - 30")
        .execute(&pool)
        .await
        .unwrap();
    let late = admin.get(&path_of(&invoice)).await.expect(200);
    assert_eq!(late["status"], "overdue");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn credit_notes_take_back_and_bill_again(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let invoice = issued(&mut admin, acme.project).await;
    let path = format!("{}/credit-notes", path_of(&invoice));
    let credit = |line: usize, net: i64, bill_again: bool| {
        json!({
            "reason": "Link was down", "bill_again": bill_again,
            "lines": [{ "line_id": invoice["lines"][line]["id"], "net": net }],
        })
    };

    let note = admin
        .post(&path, credit(0, 100_000, false))
        .await
        .expect(201);
    assert!(note["number"].as_str().unwrap().starts_with("CN/"));
    assert_eq!(note["total"], 118_000);
    assert_eq!(note["corrects"]["number"], invoice["number"]);
    let after = admin.get(&path_of(&invoice)).await.expect(200);
    assert_eq!(after["open"], 885_000);
    assert_eq!(after["lines"][0]["credited"], 100_000);

    // Only what is left can be taken back.
    admin
        .post(&path, credit(0, 500_001, false))
        .await
        .expect(422);
    admin.post(&path, credit(1, 1, true)).await.expect(422);
    assert!(run_billing(&mut admin, acme.project).await.is_empty());

    // The static IP, completely: its period is free again.
    admin
        .post(&path, credit(1, 150_000, true))
        .await
        .expect(201);
    let again = run_billing(&mut admin, acme.project).await;
    let draft = admin
        .get(&format!("/api/invoices/{}", again[0]))
        .await
        .expect(200);
    assert_eq!(draft["net"], 150_000);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn says_what_is_missing(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    add_example_charges(&mut admin, acme.link).await;
    let path = format!("/api/projects/{}/upcoming-invoices", acme.project);
    let plan = admin.get(&path).await.expect(200);
    assert_eq!(plan["invoices"], json!([]));
    assert_eq!(plan["problems"].as_array().unwrap().len(), 1);

    add_seller(&mut admin).await;
    let plan = admin.get(&format!("{path}?days=100")).await.expect(200);
    assert_eq!(plan["problems"], json!([]));
    assert_eq!(plan["invoices"][0]["net"], 850_000);
    assert_eq!(plan["invoices"][1]["net"], 750_000);

    // Without an address the draft waits, and takes no number.
    let mut profile = profile_details(json!({ "is_default": true }));
    profile["address"] = json!(null);
    admin
        .put(&format!("/api/billing-profiles/{}", acme.profile), profile)
        .await
        .expect(200);
    let draft = run_billing(&mut admin, acme.project).await[0];
    let issue = format!("/api/invoices/{draft}/issue");
    let error = admin.post(&issue, Value::Null).await.expect(409);
    assert!(error["message"].as_str().unwrap().contains("address"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn economic_zones_need_their_sentence(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({ "is_zero_rated": true })).await;
    let draft = run_billing(&mut admin, acme.project).await[0];
    let issue = format!("/api/invoices/{draft}/issue");
    admin.post(&issue, Value::Null).await.expect(409);

    let sellers = admin.get("/api/sellers").await.expect(200);
    let mut details = seller_details();
    details["zero_rated_note"] = json!("Supply to SEZ under LUT without payment of tax");
    let seller = format!("/api/sellers/{}", id_of(&sellers[0]));
    admin.put(&seller, details.clone()).await.expect(200);
    let invoice = admin.post(&issue, Value::Null).await.expect(200);
    assert_eq!(
        (&invoice["tax"], &invoice["total"]),
        (&json!(0), &json!(850_000))
    );
    assert_eq!(invoice["note"], details["zero_rated_note"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_see_their_issued_invoices_only(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let mut customer = app
        .customer_of("customer@example.com", &[acme.project])
        .await;
    let mut stranger = app.customer_of("stranger@example.com", &[]).await;

    let draft = run_billing(&mut admin, acme.project).await[0];
    let path = format!("/api/invoices/{draft}");
    customer.get(&path).await.expect(404);
    admin
        .post(&format!("{path}/issue"), Value::Null)
        .await
        .expect(200);
    admin
        .post(&format!("{path}/payments"), payment(1_000, 0))
        .await
        .expect(201);

    let invoice = customer.get(&path).await.expect(200);
    assert_eq!(invoice["payments"][0]["note"], Value::Null);
    let pdf = customer.get(&format!("{path}/pdf")).await;
    assert_eq!(pdf.status, 200);
    assert!(pdf.bytes.starts_with(b"%PDF"));
    let list = customer.get("/api/invoices").await.expect(200);
    assert_eq!(list["total"], 1);
    customer
        .get(&format!("/api/projects/{}/upcoming-invoices", acme.project))
        .await
        .expect(403);

    stranger.get(&path).await.expect(404);
    stranger.get(&format!("{path}/pdf")).await.expect(404);
    let list = stranger.get("/api/invoices").await.expect(200);
    assert_eq!(list["total"], 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_step_needs_its_permission(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, "KL", json!({})).await;
    let mut nobody = app
        .signed_in_with("nobody@example.com", &["links.view"])
        .await;
    nobody.get("/api/invoices").await.expect(403);

    let mut viewer = app
        .signed_in_with(
            "viewer@example.com",
            &["customer_invoices.view", "projects.view"],
        )
        .await;
    let create = format!("/api/projects/{}/invoices", acme.project);
    viewer.post(&create, Value::Null).await.expect(403);
    let draft = run_billing(&mut admin, acme.project).await[0];
    let path = format!("/api/invoices/{draft}");
    viewer.get(&path).await.expect(200);
    viewer.delete(&path).await.expect(403);
    viewer
        .post(&format!("{path}/issue"), Value::Null)
        .await
        .expect(403);
    viewer
        .post(&format!("{path}/payments"), payment(1, 0))
        .await
        .expect(403);
    let credit = json!({ "reason": "No", "lines": [] });
    viewer
        .post(&format!("{path}/credit-notes"), credit)
        .await
        .expect(403);
    viewer
        .delete(&format!("/api/payments/{draft}"))
        .await
        .expect(403);
}
