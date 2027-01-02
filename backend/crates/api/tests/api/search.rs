//! One search over everything.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_billed_project, add_charge, add_link, add_location, add_project,
    add_seller, id_of, link_details, location_details, option_id, quarterly, run_billing,
    ticket_details,
};

/// Searches, and returns the groups.
async fn find(client: &mut TestClient, text: &str) -> Vec<Value> {
    let path = format!("/api/search?text={}", text.replace(' ', "%20"));
    let groups = client.get(&path).await.expect(200);
    groups.as_array().unwrap().clone()
}

/// The kinds that were found and how many of each, in alphabetical order.
async fn counts(client: &mut TestClient, text: &str) -> Vec<(String, i64)> {
    let groups = find(client, text).await;
    let mut counts: Vec<_> = groups
        .iter()
        .map(|group| {
            let kind = group["kind"].as_str().unwrap().to_owned();
            (kind, group["total"].as_i64().unwrap())
        })
        .collect();
    counts.sort();
    counts
}

fn once(kinds: &[&str]) -> Vec<(String, i64)> {
    kinds.iter().map(|kind| ((*kind).to_owned(), 1)).collect()
}

/// Runs a statement with up to one id, for records whose endpoints have tests of
/// their own.
async fn run(pool: &PgPool, sql: &'static str, id: Uuid) {
    sqlx::query(sql).bind(id).execute(pool).await.unwrap();
}

/// A project with one of everything, each with "zebra" in a place that only
/// staff see.
struct Site {
    project: Uuid,
    link: Uuid,
    ticket: Uuid,
}

async fn add_site(pool: &PgPool, admin: &mut TestClient) -> Site {
    let project = add_project(admin, "Acme").await;
    let location = add_location(admin, project, "Kochi").await;
    let mut link = link_details(admin, "Primary").await;
    link["details"] = json!({ "order_number": "zebra", "installer_phone": "+91 98470 12345" });
    let body = json!({ "location_id": location, "is_installed": false, "link": link });
    let link = id_of(&admin.post("/api/links", body).await.expect(201));
    // The ticket that followed the new link would be a second match.
    run(pool, "DELETE FROM tickets WHERE link_id = $1", link).await;

    let mut ticket = ticket_details(admin, "Link down", "No internet").await;
    ticket["link_id"] = json!(link);
    ticket["is_for_customer"] = json!(true);
    let ticket = id_of(&admin.post("/api/tickets", ticket).await.expect(201));
    run(
        pool,
        "UPDATE tickets SET tags = '{zebra}' WHERE id = $1",
        ticket,
    )
    .await;
    let entries = format!("/api/tickets/{ticket}/entries");
    let note = json!({ "body": "zebra note" });
    admin.post(&entries, note).await.expect(201);

    let contact = json!({
        "owner": { "kind": "link", "id": link },
        "contact": { "name": "Anu", "phone": "0484 2345678", "notes": "zebra" },
    });
    admin.post("/api/contacts", contact).await.expect(201);
    for statement in [
        "INSERT INTO files (id, link_id, name, audience, format, size_bytes)
         VALUES (gen_random_uuid(), $1, 'zebra.pdf', 'staff', 'pdf', 1)",
        "INSERT INTO files (id, link_id, name, audience, format, size_bytes)
         VALUES (gen_random_uuid(), $1, 'giraffe.pdf', 'costs', 'pdf', 1)",
        "INSERT INTO link_credentials (id, link_id, kind, name, username)
         VALUES (gen_random_uuid(), $1, 'router', 'Router', 'zebra')",
        "INSERT INTO charges (id, link_id, side, type_id, description, currency, amount, quantity,
                              unit, price_every, bill_every, timing, starts_on)
         SELECT gen_random_uuid(), $1, 'isp', id, 'giraffe rent', 'INR', 100, 1,
                'month', 1, 1, 'advance', '2027-01-01'
         FROM list_options WHERE list = 'charge_type' LIMIT 1",
    ] {
        run(pool, statement, link).await;
    }
    Site {
        project,
        link,
        ticket,
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn words_can_be_in_different_places(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let site = add_site(&pool, &mut admin).await;
    let other = add_project(&mut admin, "Other").await;
    let chennai = add_location(&mut admin, other, "Chennai").await;
    add_link(&mut admin, chennai, "Primary").await;

    let groups = find(&mut admin, "KOCHI jio 9847012345").await;
    assert_eq!(groups.len(), 1, "{groups:?}");
    let hit = &groups[0]["hits"][0];
    assert_eq!(groups[0]["kind"], "link");
    assert_eq!(hit["target"], json!({ "page": "link", "id": site.link }));
    assert_eq!(hit["title"], "Jio, Primary");
    assert_eq!(hit["context"], "Acme, Kochi");
    assert_eq!(hit["status"], "requested");
    let reason = json!({ "label": "Installer phone", "value": "+91 98470 12345" });
    assert_eq!(hit["reason"], reason);

    // A match in the name or place comes before one in another detail.
    let mut ticket = ticket_details(&mut admin, "Link down", "Slow").await;
    ticket["location_id"] = json!(chennai);
    admin.post("/api/tickets", ticket.clone()).await.expect(201);
    ticket["location_id"] = Value::Null;
    ticket["description"] = json!("Like the one in Chennai");
    admin.post("/api/tickets", ticket).await.expect(201);
    let path = "/api/search?text=chennai%20slow&kind=ticket";
    let found = admin.get(path).await.expect(200);
    assert_eq!(found[0]["hits"][0]["context"], "Other, Chennai");
    assert_eq!(found[0]["hits"][1]["reason"]["label"], "Description");

    // What was typed exactly comes before what only contains it.
    let code = hit["code"].as_str().unwrap();
    assert_eq!(find(&mut admin, code).await[0]["kind"], "link");
    // Wildcards of SQL mean nothing.
    assert!(find(&mut admin, "%%").await.is_empty());
    assert!(find(&mut admin, "zebra giraffe kochi").await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn staff_find_every_kind_that_they_can_open(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_site(&pool, &mut admin).await;
    let on_site = ["contact", "file", "link", "login", "ticket", "ticket_entry"];
    assert_eq!(counts(&mut admin, "zebra").await, once(&on_site));
    assert_eq!(
        counts(&mut admin, "giraffe").await,
        once(&["charge", "file"])
    );
    for (text, kind) in [
        ("airtel", "isp"),
        ("admin@example.com", "user"),
        ("network", "team"),
        ("noc lead", "role"),
    ] {
        let found = counts(&mut admin, text).await;
        assert!(found.iter().any(|(found, _)| found == kind), "{text}");
    }

    let mut network = app.signed_in_with("n@example.com", &["links.view"]).await;
    assert_eq!(
        counts(&mut network, "zebra").await,
        once(&["contact", "file", "link", "login"])
    );
    assert!(counts(&mut network, "giraffe").await.is_empty());
    let mut nobody = app.signed_in_with("x@example.com", &["alerts.view"]).await;
    assert!(counts(&mut nobody, "zebra").await.is_empty());
    assert!(counts(&mut nobody, "admin").await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_find_only_what_is_theirs_and_not_internal(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let site = add_site(&pool, &mut admin).await;
    let other = add_project(&mut admin, "Other").await;
    let mut customer = app.customer_of("c@example.com", &[site.project]).await;
    let mut stranger = app.customer_of("o@example.com", &[other]).await;

    assert!(find(&mut customer, "zebra").await.is_empty());
    assert!(find(&mut customer, "giraffe").await.is_empty());
    assert!(find(&mut customer, "example.com").await.is_empty());
    // Each record is found by what the customer does see of it.
    let on_site = ["contact", "link", "location", "ticket"];
    assert_eq!(counts(&mut customer, "kochi").await, once(&on_site));
    let contact = &find(&mut customer, "04842345678").await[0]["hits"][0];
    assert_eq!(contact["reason"]["label"], "Phone");

    let entries = format!("/api/tickets/{}/entries", site.ticket);
    let reply = json!({ "body": "Engineer on the way", "is_public": true });
    admin.post(&entries, reply).await.expect(201);
    let found = counts(&mut customer, "engineer").await;
    assert_eq!(found, once(&["ticket_entry"]));

    run(
        &pool,
        "INSERT INTO files (id, ticket_id, name, audience, format, size_bytes)
         VALUES (gen_random_uuid(), $1, 'engineer.pdf', 'customer', 'pdf', 1)",
        site.ticket,
    )
    .await;
    let found = counts(&mut customer, "engineer").await;
    assert_eq!(found, once(&["file", "ticket_entry"]));
    run(
        &pool,
        "UPDATE tickets SET is_for_customer = FALSE WHERE id = $1",
        site.ticket,
    )
    .await;
    assert!(find(&mut customer, "engineer").await.is_empty());
    assert!(find(&mut customer, "internet").await.is_empty());

    for text in ["kochi", "jio", "acme", "anu", "engineer"] {
        assert!(find(&mut stranger, text).await.is_empty(), "{text}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn invoices_are_found_by_number_amount_and_payment(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_seller(&mut admin).await;
    let billed = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    crate::support::add_example_charges(&mut admin, billed.link).await;
    let invoice = run_billing(&mut admin, billed.project).await[0];
    let mut customer = app.customer_of("c@example.com", &[billed.project]).await;
    let found = counts(&mut admin, "acme draft").await;
    assert!(found.contains(&("invoice".to_owned(), 1)), "{found:?}");
    assert!(find(&mut customer, "draft").await.is_empty());

    let path = format!("/api/invoices/{invoice}");
    let issued = admin.post(&format!("{path}/issue"), Value::Null).await;
    let issued = issued.expect(200);
    run(
        &pool,
        "INSERT INTO payments (id, invoice_id, paid_on, method, reference, amount, note)
         VALUES (gen_random_uuid(), $1, '2027-01-01', 'upi', 'UTR5566', 100, 'bounced twice')",
        invoice,
    )
    .await;
    let total = issued["net"].as_i64().unwrap() + issued["tax"].as_i64().unwrap();
    let amount = format!("{}.{:02}", total / 100, total % 100);
    for text in [issued["number"].as_str().unwrap(), &amount, "utr5566"] {
        let groups = find(&mut customer, text).await;
        let target = json!({ "page": "invoice", "id": invoice });
        assert_eq!(groups[0]["hits"][0]["target"], target, "{text}");
    }
    assert!(find(&mut customer, "bounced").await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn hidden_fields_are_not_searched(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    add_site(&pool, &mut admin).await;
    sqlx::query(
        "INSERT INTO field_settings (id, record, key, is_shown)
         VALUES (gen_random_uuid(), 'link', 'installer_phone', FALSE)",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(find(&mut admin, "98470").await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn one_kind_gives_more_matches(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    for number in 1..=7 {
        let location = location_details(&format!("Branch {number}"));
        let body = json!({ "project_id": project, "location": location });
        admin.post("/api/locations", body).await.expect(201);
    }
    let all = find(&mut admin, "branch").await;
    assert_eq!(all[0]["total"], 7);
    assert_eq!(all[0]["hits"].as_array().unwrap().len(), 5);
    let path = "/api/search?text=branch&kind=location";
    let one = admin.get(path).await.expect(200);
    assert_eq!(one[0]["hits"].as_array().unwrap().len(), 7);

    let error = admin.get("/api/search?text=b").await.expect(422);
    assert!(error["fields"]["text"].is_string());
    app.visitor().get(path).await.expect(401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn what_we_pay_is_found_by_those_who_may_see_it(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_billed_project(&pool, &mut admin, "Acme", "KL", json!({})).await;
    let mut cost = quarterly(&mut admin, "Internet plan", 100_000).await;
    cost["side"] = json!("isp");
    add_charge(&mut admin, acme.link, cost).await;
    let dues = admin.get("/api/isp-dues?days=0").await.expect(200);
    let due = &dues["items"][0];
    let payment = json!({
        "isp_id": due["isp_id"], "paid_on": due["due_on"], "method": "upi",
        "reference": "zebra", "lines": [{
            "charge_id": due["charge_id"], "period_start": due["period_start"],
            "period_end": due["period_end"], "net": due["net"], "tax": due["tax"],
        }],
    });
    admin.post("/api/isp-payments", payment).await.expect(201);
    for (kind, list) in [
        ("office", "office_expense_type"),
        ("location", "location_expense_type"),
    ] {
        let expense = json!({
            "kind": kind, "location_id": due["location_id"], "amount": 100, "currency": "INR",
            "type_id": option_id(&mut admin, list, "Other").await, "spent_on": due["due_on"],
            "description": "zebra food", "method": "cash",
        });
        admin.post("/api/expenses", expense).await.expect(201);
    }

    let all = vec![("expense".to_owned(), 2), ("isp_payment".to_owned(), 1)];
    assert_eq!(counts(&mut admin, "zebra").await, all);
    let mut field = app
        .signed_in_with("field@example.com", &["location_expenses.view"])
        .await;
    assert_eq!(counts(&mut field, "zebra").await, once(&["expense"]));
    let mut payer = app
        .signed_in_with("payer@example.com", &["isp_payments.view"])
        .await;
    assert_eq!(counts(&mut payer, "zebra").await, once(&["isp_payment"]));
    let mut customer = app.customer_of("c@example.com", &[acme.project]).await;
    assert!(counts(&mut customer, "zebra").await.is_empty());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_state_is_looked_for_in_every_record(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let mut admin = app.admin().await;
    let acme = add_project(&mut admin, "Acme").await;
    let kochi = add_location(&mut admin, acme, "Kochi").await;
    let link = add_link(&mut admin, kochi, "Primary").await;
    // The ticket that followed the new link would be counted as well.
    run(&pool, "DELETE FROM tickets WHERE link_id = $1", link).await;
    let mut ticket = ticket_details(&mut admin, "Link down", "Printer jam").await;
    ticket["location_id"] = json!(kochi);
    ticket["is_for_customer"] = json!(true);
    let oldest = id_of(&admin.post("/api/tickets", ticket.clone()).await.expect(201));
    // More tickets than one kind returns, all newer, so the oldest is not
    // among the best matches of "jam".
    for _ in 0..50 {
        admin.post("/api/tickets", ticket.clone()).await.expect(201);
    }
    sqlx::query(
        "UPDATE tickets SET status_id = (SELECT id FROM ticket_statuses
                                          WHERE status_group = 'resolved' LIMIT 1)
         WHERE id <> $1",
    )
    .bind(oldest)
    .execute(&pool)
    .await
    .unwrap();

    for path in [
        "/api/search?kind=ticket&state=open",
        "/api/search?text=jam&kind=ticket&state=open",
        "/api/search?text=&kind=ticket&state=open",
    ] {
        let found = admin.get(path).await.expect(200);
        assert_eq!(found[0]["total"], 1, "{path}");
        assert_eq!(found[0]["hits"][0]["id"], json!(oldest), "{path}");
    }
    let resolved = admin.get("/api/search?kind=ticket&state=resolved").await;
    assert_eq!(resolved.expect(200)[0]["total"], 50);
    let paused = admin.get("/api/search?kind=ticket&state=paused").await;
    assert!(paused.expect(200).as_array().unwrap().is_empty());

    // Links by their stage, projects and locations by their status.
    let found = admin.get("/api/search?kind=link&state=requested").await;
    assert_eq!(found.expect(200)[0]["total"], 1);
    let found = admin.get("/api/search?kind=link&state=live").await;
    assert!(found.expect(200).as_array().unwrap().is_empty());
    let found = admin.get("/api/search?kind=project&state=active").await;
    assert_eq!(found.expect(200)[0]["hits"][0]["id"], json!(acme));
    let found = admin
        .get("/api/search?text=kochi&kind=location&state=closed")
        .await;
    assert!(found.expect(200).as_array().unwrap().is_empty());

    // A state needs a kind that has it, and without one, words are needed.
    let error = admin.get("/api/search?state=open").await.expect(422);
    assert!(error["fields"]["state"].is_string());
    let error = admin
        .get("/api/search?kind=ticket&state=live")
        .await
        .expect(422);
    assert!(error["fields"]["state"].is_string());
    let error = admin.get("/api/search?kind=ticket").await.expect(422);
    assert!(error["fields"]["text"].is_string());

    // Customers still find only their own tickets, and nobody else's.
    let other = add_project(&mut admin, "Other").await;
    let mut customer = app.customer_of("c@example.com", &[acme]).await;
    let mut stranger = app.customer_of("o@example.com", &[other]).await;
    let path = "/api/search?kind=ticket&state=open";
    assert_eq!(customer.get(path).await.expect(200)[0]["total"], 1);
    assert!(
        stranger
            .get(path)
            .await
            .expect(200)
            .as_array()
            .unwrap()
            .is_empty()
    );
    let mut nobody = app.signed_in_with("x@example.com", &["alerts.view"]).await;
    assert!(
        nobody
            .get(path)
            .await
            .expect(200)
            .as_array()
            .unwrap()
            .is_empty()
    );
    app.visitor().get(path).await.expect(401);
}
