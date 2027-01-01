//! What ISPs have to be paid, payments to them, and refunds.

use chrono::{Days, NaiveDate};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    BilledProject, TestApp, TestClient, add_billed_project, add_charge, add_link, id_of,
    link_details, months_later, quarterly, today,
};

/// Adds what we pay for a link since `days_ago`, every month in advance.
async fn add_cost(client: &mut TestClient, link: Uuid, kind: &str, days_ago: u64) -> Uuid {
    let mut cost = quarterly(client, kind, 100_000).await;
    cost["side"] = json!("isp");
    cost["cycle"]["bill_every"] = json!(1);
    cost["starts_on"] = json!(today() - Days::new(days_ago));
    add_charge(client, link, cost).await
}

/// A live Jio link with a plan and a static IP that cost ₹1,000 a month each, both
/// due since `days_ago`.
async fn ready(pool: &PgPool, admin: &mut TestClient, days_ago: u64) -> BilledProject {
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
async fn dues(client: &mut TestClient, filter: &str) -> Value {
    let path = format!("/api/isp-dues?{filter}");
    client.get(&path).await.expect(200)
}

/// A payment for these lines of the list of what is due.
fn payment(dues: &[&Value]) -> Value {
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

async fn pay(client: &mut TestClient, dues: &[&Value]) -> Value {
    let body = payment(dues);
    client.post("/api/isp-payments", body).await.expect(201)
}

fn path_of(payment: &Value) -> String {
    format!("/api/isp-payments/{}", id_of(payment))
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn what_is_paid_is_not_due_until_the_next_month(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 0).await;

    let list = dues(&mut admin, "days=0").await;
    assert_eq!(list["total"], 2, "{list}");
    let first = &list["items"][0];
    assert_eq!(
        (&first["net"], &first["tax"], &first["is_first"]),
        (&json!(100_000), &json!(18_000), &json!(true))
    );
    assert_eq!(list["totals"][0]["coming"], 236_000);
    assert_eq!(list["totals"][0]["overdue"], 0);

    // One bill of the ISP often covers several things.
    let both = [first, &list["items"][1]];
    let paid = pay(&mut admin, &both).await;
    assert_eq!(
        (&paid["status"], &paid["net"], &paid["tax"]),
        (&json!("paid"), &json!(200_000), &json!(36_000))
    );
    assert_eq!(paid["lines"].as_array().unwrap().len(), 2);
    assert_eq!(dues(&mut admin, "days=0").await["total"], 0);
    let next = dues(&mut admin, "days=35").await;
    assert_eq!(next["total"], 2);
    assert_eq!(next["items"][0]["is_first"], false);
    assert_eq!(
        next["items"][0]["period_start"],
        json!(months_later(1) + Days::new(1))
    );

    // Paying the same days again is refused, also if only some of them overlap.
    let again = admin.post("/api/isp-payments", payment(&both)).await;
    again.expect(409);
    let mut overlap = payment(&[first]);
    overlap["lines"][0]["period_start"] = first["period_end"].clone();
    admin.post("/api/isp-payments", overlap).await.expect(409);

    let found = admin
        .get(&format!(
            "/api/isp-payments?search=jio-1&status=paid&link_id={}",
            acme.link
        ))
        .await
        .expect(200);
    assert_eq!(found["total"], 1);
    assert_eq!(found["items"][0]["line_count"], 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn static_ip_addresses_have_a_list_of_their_own(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 3).await;
    let all = dues(&mut admin, "days=-1").await;
    assert_eq!(all["totals"][0]["overdue_count"], 2);
    let item = |list: &Value| {
        let items = list["items"].as_array().unwrap().clone();
        let found = items
            .into_iter()
            .find(|due| due["description"] == "Static IP");
        found.unwrap()
    };
    let address = item(&all);
    let filter = format!("type_id={}", address["type_id"].as_str().unwrap());
    assert_eq!(dues(&mut admin, &filter).await["total"], 2);
    assert_eq!(
        dues(&mut admin, &format!("{filter}&days=-1")).await["total"],
        1
    );
    pay(&mut admin, &[&address]).await;
    assert_eq!(
        dues(&mut admin, &format!("{filter}&days=-1")).await["total"],
        0
    );
    let paid = admin
        .get(&format!("/api/isp-payments?{filter}"))
        .await
        .expect(200);
    assert_eq!(paid["total"], 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_that_is_not_live_waits_after_its_first_payment(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 70).await;
    let set_stage = async |stage: &'static str, live_on: Option<NaiveDate>| {
        sqlx::query("UPDATE links SET stage = $2, live_on = $3 WHERE id = $1")
            .bind(acme.link)
            .bind(stage)
            .bind(live_on)
            .execute(&pool)
            .await
            .unwrap();
    };
    assert_eq!(dues(&mut admin, "days=0").await["total"], 6);
    set_stage("ordered", None).await;
    assert_eq!(dues(&mut admin, "days=0").await["total"], 2);
    set_stage("not_feasible", None).await;
    assert_eq!(dues(&mut admin, "days=0").await["total"], 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_rejected_payment_is_due_again_and_keeps_its_reason(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let paid = pay(&mut admin, &[&list["items"][0]]).await;
    let reject = format!("{}/reject", path_of(&paid));
    let empty = admin.post(&reject, json!({ "reason": " " })).await;
    assert!(empty.expect(422)["fields"]["reason"].is_string());
    let reason = json!({ "reason": "The bank sent it back" });
    let rejected = admin.post(&reject, reason.clone()).await.expect(200);
    assert_eq!(
        (&rejected["status"], &rejected["reason"]),
        (&json!("rejected"), &json!("The bank sent it back"))
    );
    admin.post(&reject, reason).await.expect(409);
    let change = admin
        .put(&path_of(&paid), payment(&[&list["items"][0]]))
        .await;
    change.expect(409);

    assert_eq!(dues(&mut admin, "days=0").await["total"], 2);
    pay(&mut admin, &[&list["items"][0]]).await;
    let history = format!(
        "/api/history?entity_type=isp_payment&entity_id={}",
        id_of(&paid)
    );
    assert_eq!(admin.get(&history).await.expect(200)["total"], 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_payment_can_be_corrected(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let (one, two) = (&list["items"][0], &list["items"][1]);
    let paid = pay(&mut admin, &[one]).await;

    // The ISP's bill runs a few days longer than the cost says.
    let mut input = payment(&[one]);
    input["lines"][0]["period_end"] = json!(months_later(1) + Days::new(5));
    input["lines"][0]["net"] = json!(120_000);
    input["withheld"] = json!(12_000);
    let changed = admin.put(&path_of(&paid), input.clone()).await.expect(200);
    assert_eq!(
        (&changed["net"], &changed["withheld"]),
        (&json!(120_000), &json!(12_000))
    );
    let next = dues(&mut admin, "days=40").await;
    let items = next["items"].as_array().unwrap();
    let later = items
        .iter()
        .rfind(|due| due["charge_id"] == one["charge_id"])
        .unwrap();
    assert_eq!(later["period_start"], json!(months_later(1) + Days::new(6)));

    let other = admin.put(&path_of(&paid), payment(&[two])).await;
    other.expect(409);
    input["paid_on"] = json!(today() + Days::new(1));
    let error = admin.put(&path_of(&paid), input).await.expect(422);
    assert!(error["fields"]["paid_on"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn one_payment_is_for_one_isp(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let isps = admin.get("/api/isps").await.expect(200);
    let isps = isps.as_array().unwrap();
    let other = isps.iter().find(|isp| isp["name"] != "Jio").unwrap();
    let mut input = payment(&[&list["items"][0]]);
    input["isp_id"] = other["id"].clone();
    let error = admin.post("/api/isp-payments", input).await.expect(422);
    assert!(error["fields"]["isp_id"].is_string());

    let mut unknown = payment(&[&list["items"][0]]);
    unknown["lines"][0]["charge_id"] = json!(Uuid::now_v7());
    admin.post("/api/isp-payments", unknown).await.expect(404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn months_without_a_payment_leave_the_list(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let periods = payment(&[&list["items"][0], &list["items"][1]])["lines"].clone();
    let body = json!({ "reason": "Paid before we used RouteDesk", "periods": periods });
    admin
        .post("/api/isp-dues/waive", body.clone())
        .await
        .expect(204);
    admin.post("/api/isp-dues/waive", body).await.expect(409);
    assert_eq!(dues(&mut admin, "days=0").await["total"], 0);
    let waived = admin
        .get("/api/isp-payments?status=waived")
        .await
        .expect(200);
    let waived = &waived["items"][0];
    assert_eq!(
        (&waived["net"], &waived["reason"]),
        (&json!(0), &json!("Paid before we used RouteDesk"))
    );

    let undo = json!({ "reason": "It was not paid after all" });
    admin
        .post(&format!("{}/reject", path_of(waived)), undo)
        .await
        .expect(200);
    assert_eq!(dues(&mut admin, "days=0").await["total"], 2);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn refunds_never_exceed_what_was_paid(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let paid = pay(&mut admin, &[&list["items"][0]]).await;
    let path = format!("{}/refunds", path_of(&paid));
    let refund = |status: &str, amount: i64| {
        json!({
            "status": status, "requested_on": today(), "amount": amount,
            "reason": "Not feasible", "settled_on": today(), "reference": "REF-9",
        })
    };
    let ask = |amount: i64| json!({ "line_id": paid["lines"][0]["id"], "refund": refund("requested", amount) });
    let error = admin.post(&path, ask(118_001)).await.expect(422);
    assert!(error["fields"]["amount"].is_string());
    let first = admin.post(&path, ask(100_000)).await.expect(201);
    assert_eq!(first["settled_on"], Value::Null);
    admin.post(&path, ask(18_001)).await.expect(422);
    let mut stranger = ask(1);
    stranger["line_id"] = json!(Uuid::now_v7());
    admin.post(&path, stranger).await.expect(422);

    // Money that is on its way back did arrive there first.
    let reject = format!("{}/reject", path_of(&paid));
    let reason = json!({ "reason": "Mistake" });
    admin.post(&reject, reason.clone()).await.expect(409);

    let one = format!("/api/isp-refunds/{}", id_of(&first));
    let received = admin.put(&one, refund("received", 118_000)).await;
    assert_eq!(received.expect(200)["status"], "received");
    let after = admin.get(&path_of(&paid)).await.expect(200);
    assert_eq!(after["refunded"], 118_000);
    let list = admin
        .get("/api/isp-refunds?status=received&search=ref-9")
        .await
        .expect(200);
    assert_eq!(list["total"], 1);

    admin.delete(&one).await.expect(204);
    admin.delete(&one).await.expect(404);
    admin.post(&reject, reason).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn bills_and_proofs_are_kept_for_staff(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let paid = pay(&mut admin, &[&list["items"][0]]).await;
    let missing = "/api/isp-payments?is_bill_missing=true";
    assert_eq!(admin.get(missing).await.expect(200)["total"], 1);

    let options = admin.get("/api/list-options").await.expect(200);
    let options = options.as_array().unwrap();
    let bill = options
        .iter()
        .find(|option| option["meaning"] == "isp_bill")
        .unwrap();
    let path = format!(
        "/api/files?owner_kind=isp_payment&owner_id={}&name=bill.pdf&audience=customer&type_id={}",
        id_of(&paid),
        bill["id"].as_str().unwrap()
    );
    let file = b"%PDF-1.7 a bill".to_vec();
    let uploaded = admin.post_file(&path, file.clone()).await.expect(201);
    assert_eq!(uploaded["audience"], "staff");
    assert_eq!(admin.get(missing).await.expect(200)["total"], 0);
    assert_eq!(
        admin.get(&path_of(&paid)).await.expect(200)["has_bill"],
        true
    );
    let change = json!({ "name": "bill.pdf", "audience": "customer", "type_id": bill["id"] });
    let changed = admin
        .put(&format!("/api/files/{}", id_of(&uploaded)), change)
        .await
        .expect(200);
    assert_eq!(changed["audience"], "staff");

    // Whoever records payments adds the proof, but cannot touch other files.
    let mut clerk = app
        .signed_in_with(
            "clerk@example.com",
            &["isp_payments.view", "isp_payments.create"],
        )
        .await;
    clerk.post_file(&path, file.clone()).await.expect(201);
    let content = format!("/api/files/{}/content", id_of(&uploaded));
    assert_eq!(clerk.get(&content).await.status, 200);
    clerk
        .delete(&format!("/api/files/{}", id_of(&uploaded)))
        .await
        .expect(403);

    let mut customer = app.customer_of("c@example.com", &[acme.project]).await;
    assert!(customer.get(&content).await.status >= 403);
    assert!(customer.post_file(&path, file).await.status >= 403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn records_with_payments_stay(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let due = &list["items"][0];
    pay(&mut admin, &[due]).await;

    let charge = format!("/api/charges/{}", due["charge_id"].as_str().unwrap());
    let error = admin.delete(&charge).await.expect(409);
    assert!(error["message"].as_str().unwrap().contains("ISP payment"));
    let link = admin.delete(&format!("/api/links/{}", acme.link)).await;
    let error = link.expect(409);
    assert!(error["message"].as_str().unwrap().contains("ISP payment"));
    let project = format!("/api/projects/{}", acme.project);
    admin.delete(&project).await.expect(409);

    // Another charge was not paid, so it can go.
    let other = &list["items"][1];
    let charge = format!("/api/charges/{}", other["charge_id"].as_str().unwrap());
    admin.delete(&charge).await.expect(204);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn each_step_needs_its_permission(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let body = payment(&[&list["items"][0]]);
    let waiver = json!({ "reason": "Free", "periods": body["lines"] });
    let paid = pay(&mut admin, &[&list["items"][0]]).await;
    let path = path_of(&paid);
    let refund = json!({
        "status": "requested", "requested_on": today(), "amount": 1, "reason": "Too much",
    });
    let ask = json!({ "line_id": paid["lines"][0]["id"], "refund": refund });
    let refund_id = id_of(
        &admin
            .post(&format!("{path}/refunds"), ask.clone())
            .await
            .expect(201),
    );
    let refund_path = format!("/api/isp-refunds/{refund_id}");

    let mut viewer = app
        .signed_in_with("viewer@example.com", &["isp_payments.view"])
        .await;
    let mut nobody = app
        .signed_in_with("nobody@example.com", &["links.view", "charges.view"])
        .await;
    let mut customer = app.customer_of("c@example.com", &[acme.project]).await;
    let history = format!(
        "/api/history?entity_type=isp_payment&entity_id={}",
        id_of(&paid)
    );
    let reads = [
        "/api/isp-dues",
        "/api/isp-payments",
        &path,
        "/api/isp-refunds",
        &history,
    ];
    for read in reads {
        viewer.get(read).await.expect(200);
        nobody.get(read).await.expect(403);
        customer.get(read).await.expect(403);
    }
    for client in [&mut viewer, &mut nobody, &mut customer] {
        let create = client.post("/api/isp-payments", body.clone()).await;
        create.expect(403);
        let waive = client.post("/api/isp-dues/waive", waiver.clone()).await;
        waive.expect(403);
        client.put(&path, body.clone()).await.expect(403);
        let reject = format!("{path}/reject");
        let reject = client.post(&reject, json!({ "reason": "No" })).await;
        reject.expect(403);
        let refunds = client.post(&format!("{path}/refunds"), ask.clone()).await;
        refunds.expect(403);
        client.put(&refund_path, refund.clone()).await.expect(403);
        client.delete(&refund_path).await.expect(403);
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_link_keeps_its_payments_when_its_isp_changes(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = ready(&pool, &mut admin, 0).await;
    let list = dues(&mut admin, "days=0").await;
    let paid = pay(&mut admin, &[&list["items"][0]]).await;
    let isps = admin.get("/api/isps").await.expect(200);
    let isps = isps.as_array().unwrap();
    let other = isps.iter().find(|isp| isp["name"] == "Airtel").unwrap();
    let mut link = link_details(&mut admin, "Primary").await;
    link["isp_id"] = other["id"].clone();
    admin
        .put(&format!("/api/links/{}", acme.link), link)
        .await
        .expect(200);

    let after = admin.get(&path_of(&paid)).await.expect(200);
    assert_eq!(after["isp_name"], "Jio");
    let next = dues(&mut admin, "days=35").await;
    assert_eq!(next["items"][0]["isp_name"], "Airtel");
    let jio = format!("/api/isps/{}", paid["isp_id"].as_str().unwrap());
    let error = admin.delete(&jio).await.expect(409);
    assert!(error["message"].is_string());
    // A second link of the location has payments of its own.
    let location = list["items"][0]["location_id"].as_str().unwrap();
    add_link(&mut admin, location.parse().unwrap(), "Backup").await;
    assert_eq!(dues(&mut admin, "days=35").await["total"], next["total"]);
}
