//! Working with many tickets: filters, groups, files, tags, merging and changes at once.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_location, add_project, add_ticket, condition, id_of, join, search,
    status_change, ticket_details, ticket_option,
};

/// Lists the subjects that match some conditions, sorted by name.
async fn subjects(client: &mut TestClient, conditions: &[Value]) -> Vec<String> {
    let sort = json!({ "field": "subject", "is_descending": false });
    let query = json!({ "conditions": conditions, "sort": sort });
    search(client, query).await["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|ticket| ticket["subject"].as_str().unwrap().to_owned())
        .collect()
}

/// Changes tickets and expects an answer.
async fn change(client: &mut TestClient, ids: &[Uuid], change: Value) -> Value {
    let body = json!({ "ticket_ids": ids, "change": change });
    client.post("/api/tickets/changes", body).await.expect(200)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn every_field_has_working_filters(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let mut body = ticket_details(&mut admin, "Link down", "A").await;
    body["location_id"] = json!(location);
    body["details"] = json!({ "cause": "Fibre cut", "follow_up_on": "2027-01-10" });
    let a = id_of(&admin.post("/api/tickets", body).await.expect(201));
    let b = add_ticket(&mut admin, "General request", "B").await;
    change(
        &mut admin,
        &[a],
        json!({ "kind": "add_tags", "tags": ["VIP"] }),
    )
    .await;

    // Everything that is offered can be asked, sorted and grouped without an error.
    let fields = admin.get("/api/ticket-fields").await.expect(200);
    for field in fields.as_array().unwrap() {
        let key = field["key"].as_str().unwrap();
        let empty = subjects(&mut admin, &[condition(key, "is_empty", &[])]).await;
        let filled = subjects(&mut admin, &[condition(key, "is_filled", &[])]).await;
        assert_eq!(empty.len() + filled.len(), 2, "{key}");
        let operators: &[(&str, &[&str])] = match field["kind"].as_str().unwrap() {
            "text" | "long_text" => &[
                ("is", &["x"]),
                ("is_not", &["x"]),
                ("contains", &["x"]),
                ("not_contains", &["x"]),
            ],
            "date" => &[
                ("is", &["today"]),
                ("before", &["2027-01-01"]),
                ("after", &["2027-01-01"]),
                ("between", &["2027-01-01", "2027-02-01"]),
                ("last_days", &["7"]),
                ("next_days", &["7"]),
            ],
            _ => &[],
        };
        for (operator, values) in operators {
            subjects(&mut admin, &[condition(key, operator, values)]).await;
        }
        if field["can_sort"] == true {
            let sort = json!({ "field": key, "is_descending": true });
            let found = search(&mut admin, json!({ "sort": sort })).await;
            assert_eq!(found["total"], 2, "{key}");
        }
        if field["can_group"] == true {
            let body = json!({ "query": {}, "group_by": key });
            admin.post("/api/tickets/groups", body).await.expect(200);
        }
    }

    for (wanted, conditions) in [
        ("A", vec![condition("project", "is", &["acme"])]),
        ("B", vec![condition("project", "is_not", &["Acme"])]),
        (
            "A",
            vec![condition("details.cause", "contains", &["FIBRE"])],
        ),
        (
            "B",
            vec![condition("details.cause", "not_contains", &["fibre"])],
        ),
        (
            "A",
            vec![condition("details.follow_up_on", "before", &["2027-01-11"])],
        ),
        ("A", vec![condition("tags", "is_any_of", &["VIP"])]),
        ("B", vec![condition("tags", "is_none_of", &["VIP"])]),
        (
            "",
            vec![condition("details.follow_up_on", "after", &["2027-01-10"])],
        ),
        ("AB", vec![condition("created_at", "last_days", &["1"])]),
        ("", vec![condition("created_at", "before", &["today"])]),
        (
            "",
            vec![
                condition("project", "is", &["Acme"]),
                condition("subject", "is", &["B"]),
            ],
        ),
    ] {
        let found = subjects(&mut admin, &conditions).await;
        assert_eq!(found.concat(), wanted, "{conditions:?}");
    }
    let high = ticket_option(&mut admin, "priorities", "High").await;
    let not_high = condition("priority", "is_none_of", &[high["id"].as_str().unwrap()]);
    assert_eq!(subjects(&mut admin, &[not_high]).await, ["B"]);

    for wrong in [
        condition("password", "is_empty", &[]),
        condition("status", "contains", &["x"]),
        condition("created_at", "last_days", &["x"]),
    ] {
        let body = json!({ "query": { "conditions": [wrong] } });
        admin.post("/api/tickets/search", body).await.expect(422);
    }
    admin.get(&format!("/api/tickets/{b}")).await.expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn groups_count_and_old_tickets_leave_the_board(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    for subject in ["A", "B", "C"] {
        add_ticket(&mut admin, "General request", subject).await;
    }
    let closed = add_ticket(&mut admin, "General request", "D").await;
    let close = status_change(&mut admin, "Open", "Closed").await;
    let path = format!("/api/tickets/{closed}/status");
    admin.post(&path, close).await.expect(200);

    let body = json!({
        "query": {}, "group_by": "status_group", "per_group": 2, "done_within_days": 14,
    });
    let path = "/api/tickets/groups";
    let groups = admin.post(path, body.clone()).await.expect(200);
    assert_eq!(groups.as_array().unwrap().len(), 2);
    assert_eq!(groups[0]["value"], "open");
    assert_eq!(groups[0]["total"], 3);
    assert_eq!(groups[0]["tickets"].as_array().unwrap().len(), 2);
    assert_eq!(groups[0]["tickets"][0]["subject"], "C");

    sqlx::query("UPDATE tickets SET resolved_at = now() - interval '20 days' WHERE id = $1")
        .bind(closed)
        .execute(&app.pool)
        .await
        .unwrap();
    let groups = admin.post(path, body).await.expect(200);
    assert_eq!(groups.as_array().unwrap().len(), 1);
    let body = json!({ "query": {}, "group_by": "subject" });
    admin.post(path, body).await.expect(422);

    let file = admin
        .post(
            "/api/tickets/export",
            json!({ "query": {}, "columns": ["status", "created_at"] }),
        )
        .await;
    assert_eq!(file.status, 200);
    assert!(file.bytes.starts_with(b"PK"), "an Excel file is a zip file");
    let body = json!({ "query": {}, "columns": ["password"] });
    admin.post("/api/tickets/export", body).await.expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_change_to_many_keeps_the_rules_of_each(pool: PgPool) {
    let app = TestApp::new(pool);
    let permissions = ["tickets.view", "tickets.create", "tickets.edit"];
    let mut employee = app.signed_in_with("e@example.com", &permissions).await;
    let fault = add_ticket(&mut employee, "Link down", "Fault").await;
    let request = add_ticket(&mut employee, "General request", "Request").await;
    let both = [fault, request];

    // Only a fault needs a cause before it can be closed.
    let closed = ticket_option(&mut employee, "statuses", "Closed").await;
    let close = json!({ "kind": "status", "status_id": closed["id"] });
    let result = change(&mut employee, &both, close).await;
    assert_eq!(result["changed_count"], 1);
    assert_eq!(result["problems"][0]["ticket_id"], json!(fault));
    let message = result["problems"][0]["message"].as_str().unwrap();
    assert!(message.starts_with("Cause: "), "{message}");

    let low = ticket_option(&mut employee, "priorities", "Low").await;
    let result = change(
        &mut employee,
        &both,
        json!({ "kind": "priority", "priority_id": low["id"] }),
    )
    .await;
    assert_eq!(result["changed_count"], 2);
    let details = json!({ "kind": "details", "details": { "cause": "Power cut" } });
    change(&mut employee, &[fault], details).await;
    let path = format!("/api/tickets/{fault}");
    let ticket = employee.get(&path).await.expect(200);
    assert_eq!(ticket["priority_name"], "Low");
    assert_eq!(ticket["details"]["cause"], "Power cut");
    assert_eq!(ticket["subject"], "Fault");

    // Employees cannot hand work to others this way either.
    let other = app.signed_in_with("o@example.com", &permissions).await;
    drop(other);
    let other = join(&app, &ticket["team_id"], "o@example.com", "employee").await;
    let assign = json!({ "kind": "assignees", "user_ids": [other] });
    let result = change(&mut employee, &both, assign).await;
    assert_eq!(result["changed_count"], 0);

    let gone = Uuid::now_v7();
    let result = change(
        &mut employee,
        &[gone],
        json!({ "kind": "team", "team_id": null }),
    )
    .await;
    assert_eq!(result["problems"][0]["code"], Value::Null);
    let body = json!({ "ticket_ids": [], "change": { "kind": "team", "team_id": null } });
    employee
        .post("/api/tickets/changes", body)
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tags_keep_one_spelling(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let a = add_ticket(&mut admin, "Link down", "A").await;
    let b = add_ticket(&mut admin, "Link down", "B").await;
    let path = format!("/api/tickets/{a}/tags");
    let tagged = admin
        .put(&path, json!({ "tags": ["VIP", " road  works "] }))
        .await
        .expect(200);
    assert_eq!(tagged["tags"], json!(["road works", "VIP"]));
    change(
        &mut admin,
        &[a, b],
        json!({ "kind": "add_tags", "tags": ["vip"] }),
    )
    .await;
    let tags = admin.get("/api/ticket-tags").await.expect(200);
    assert_eq!(tags, json!(["road works", "VIP"]));
    change(
        &mut admin,
        &[a, b],
        json!({ "kind": "remove_tags", "tags": ["VIP"] }),
    )
    .await;
    let tags = admin.get("/api/ticket-tags").await.expect(200);
    assert_eq!(tags, json!(["road works"]));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_repeated_ticket_goes_on_as_another(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let first = add_ticket(&mut admin, "Link down", "No signal").await;
    let again = add_ticket(&mut admin, "Link down", "Still no signal").await;
    let note = json!({ "body": "The customer called again" });
    let entries = format!("/api/tickets/{again}/entries");
    admin.post(&entries, note).await.expect(201);

    let path = format!("/api/tickets/{again}/merge");
    admin
        .post(&path, json!({ "into_id": again }))
        .await
        .expect(422);
    let target = admin
        .post(&path, json!({ "into_id": first }))
        .await
        .expect(200);
    assert_eq!(target["id"], json!(first));
    let merged = admin
        .get(&format!("/api/tickets/{again}"))
        .await
        .expect(200);
    assert_eq!(merged["status_group"], "resolved");
    assert_eq!(merged["merged_into_code"], "TKT-1001");
    let timeline = format!("/api/tickets/{first}/timeline");
    let timeline = admin.get(&timeline).await.expect(200);
    let texts: Vec<_> = timeline["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["entry"]["body"].as_str())
        .collect();
    assert_eq!(
        texts,
        [
            "Merged TKT-1002: Still no signal",
            "The customer called again"
        ]
    );

    // Nothing can go into a ticket that is not worked on any more.
    let third = add_ticket(&mut admin, "Link down", "Third").await;
    let path = format!("/api/tickets/{third}/merge");
    admin
        .post(&path, json!({ "into_id": again }))
        .await
        .expect(409);
    // Whoever reopens it takes it out again.
    let reopen = status_change(&mut admin, "Closed", "Reopened").await;
    let path = format!("/api/tickets/{again}/status");
    let reopened = admin.post(&path, reopen).await.expect(200);
    assert!(reopened["merged_into_id"].is_null());
}
