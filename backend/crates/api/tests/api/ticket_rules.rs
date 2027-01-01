//! Rules that change tickets by themselves.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{
    TestApp, TestClient, add_live_link, add_location, add_project, add_ticket, condition, id_of,
    join, status_change, ticket_details, ticket_option,
};

async fn add_rule(client: &mut TestClient, name: &str, trigger: &str, more: Value) -> Uuid {
    let mut rule = json!({ "name": name, "is_active": true, "trigger": trigger });
    for (key, value) in more.as_object().unwrap() {
        rule[key] = value.clone();
    }
    id_of(&client.post("/api/ticket-rules", rule).await.expect(201))
}

async fn ticket(client: &mut TestClient, id: Uuid) -> Value {
    client.get(&format!("/api/tickets/{id}")).await.expect(200)
}

/// What rules did to a ticket, oldest first: the rule and its note, or `-` for a
/// change.
async fn deeds(client: &mut TestClient, id: Uuid) -> Vec<(String, String)> {
    let path = format!("/api/tickets/{id}/timeline?per_page=100");
    let timeline = client.get(&path).await.expect(200);
    let items = timeline["items"].as_array().unwrap();
    items
        .iter()
        .rev()
        .filter_map(|item| {
            let body = item["entry"]["body"].as_str().unwrap_or("-");
            Some((item["rule_name"].as_str()?.to_owned(), body.to_owned()))
        })
        .collect()
}

fn deed(rule: &str, text: &str) -> (String, String) {
    (rule.to_owned(), text.to_owned())
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rules_act_in_order_and_do_not_start_each_other(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let high = ticket_option(&mut admin, "priorities", "High").await["id"].clone();
    let only_general = ticket_option(&mut admin, "types", "General request").await["id"].clone();
    let only_general = condition("type", "is_any_of", &[only_general.as_str().unwrap()]);
    let urgent = json!({
        "conditions": [only_general],
        "actions": [
            { "kind": "priority", "priority_id": high },
            { "kind": "add_tags", "tags": ["vip"] },
        ],
    });
    add_rule(&mut admin, "Urgent", "created", urgent).await;
    let high_text = high.as_str().unwrap();
    let second = json!({
        "conditions": [condition("priority", "is_any_of", &[high_text])],
        "actions": [{ "kind": "note", "text": "{ticket} is urgent" }],
    });
    let second = add_rule(&mut admin, "Explain", "created", second).await;
    // The first rule changes the priority, but that starts nothing.
    let chain = json!({ "actions": [{ "kind": "note", "text": "Changed" }] });
    add_rule(&mut admin, "Chain", "changed", chain).await;

    let id = add_ticket(&mut admin, "General request", "Hello").await;
    let now = ticket(&mut admin, id).await;
    assert_eq!(now["priority_name"], "High");
    assert_eq!(now["tags"], json!(["vip"]));
    let code = now["code"].as_str().unwrap();
    let expected = [
        deed("Urgent", "-"),
        deed("Urgent", "-"),
        deed("Explain", &format!("{code} is urgent")),
    ];
    assert_eq!(deeds(&mut admin, id).await, expected);

    // In the other order, the priority is not high yet when the second one looks.
    let all = admin.get("/api/ticket-rules").await.expect(200);
    let mut ids: Vec<Value> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|it| it["id"].clone())
        .collect();
    ids.retain(|id| *id != json!(second));
    ids.insert(0, json!(second));
    admin
        .put("/api/ticket-rules/order", json!({ "ids": ids }))
        .await
        .expect(200);
    let id = add_ticket(&mut admin, "General request", "Hello again").await;
    assert_eq!(deeds(&mut admin, id).await.len(), 2);
    ids.pop();
    admin
        .put("/api/ticket-rules/order", json!({ "ids": ids }))
        .await
        .expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_rule_can_watch_one_field(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let status = json!({
        "changed_fields": ["status"],
        "actions": [{ "kind": "note", "text": "Now {status}" }],
    });
    add_rule(&mut admin, "Watch", "changed", status).await;
    let id = add_ticket(&mut admin, "General request", "Hello").await;
    let tags = json!({ "tags": ["new"] });
    admin
        .put(&format!("/api/tickets/{id}/tags"), tags)
        .await
        .expect(200);
    assert!(deeds(&mut admin, id).await.is_empty());
    let change = status_change(&mut admin, "Open", "In progress").await;
    admin
        .post(&format!("/api/tickets/{id}/status"), change)
        .await
        .expect(200);
    assert_eq!(
        deeds(&mut admin, id).await,
        [deed("Watch", "Now In progress")]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn what_a_rule_cannot_do_stops_nobody(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let closed = ticket_option(&mut admin, "statuses", "Closed").await["id"].clone();
    let actions = json!({ "actions": [
        // A link that was down needs a cause, which the rule does not know.
        { "kind": "status", "status_id": closed },
        { "kind": "note", "text": "Goes on" },
    ]});
    add_rule(&mut admin, "Close at once", "created", actions).await;
    let id = add_ticket(&mut admin, "Link down", "No internet").await;
    assert_eq!(ticket(&mut admin, id).await["status_name"], "Open");
    let done: Vec<_> = deeds(&mut admin, id)
        .await
        .into_iter()
        .filter(|(rule, _)| rule == "Close at once")
        .map(|(_, text)| text)
        .collect();
    assert_eq!(done.len(), 2);
    assert_eq!(
        done[0],
        "This rule could not do everything. Cause: The status Closed needs this."
    );
    assert_eq!(done[1], "Goes on");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn silence_and_missed_targets_start_a_rule_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let silent = json!({
        "after_hours": 24, "actions": [{ "kind": "note", "text": "Still there?" }],
    });
    add_rule(&mut admin, "Remind", "silent", silent).await;
    let late = json!({ "actions": [{ "kind": "add_tags", "tags": ["late"] }] });
    add_rule(&mut admin, "Mark", "late", late).await;
    let id = add_ticket(&mut admin, "Link down", "No internet").await;
    let run = async || services::tickets::run_ticket_timer(&app.ctx).await.unwrap();
    let others = async |admin: &mut TestClient| -> usize {
        let all = deeds(admin, id).await;
        all.iter()
            .filter(|(rule, _)| rule != "Location without internet")
            .count()
    };
    run().await;
    assert_eq!(others(&mut admin).await, 0);
    sqlx::query(
        "UPDATE tickets SET active_at = now() - interval '25 hours', clock_is_stale = TRUE,
                            clock_started_at = now() - interval '25 hours'",
    )
    .execute(&app.pool)
    .await
    .unwrap();
    run().await;
    run().await;
    assert_eq!(others(&mut admin).await, 2);
    assert_eq!(ticket(&mut admin, id).await["tags"], json!(["late"]));

    // Somebody writes, and is silent again.
    let entries = format!("/api/tickets/{id}/entries");
    admin
        .post(&entries, json!({ "body": "Yes" }))
        .await
        .expect(201);
    sqlx::query("UPDATE tickets SET active_at = now() - interval '30 hours'")
        .execute(&app.pool)
        .await
        .unwrap();
    run().await;
    assert_eq!(others(&mut admin).await, 3);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn customers_get_the_reply_but_not_the_rule(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let reply = json!({ "name": "Thanks", "body": "Thank you. We look at {project}." });
    let reply = id_of(&admin.post("/api/saved-replies", reply).await.expect(201));
    let actions = json!({ "actions": [
        { "kind": "note", "text": "Only for us" },
        { "kind": "reply", "saved_reply_id": reply },
    ]});
    add_rule(&mut admin, "Secret name", "created", actions).await;
    let project = add_project(&mut admin, "Acme").await;
    let mut customer = app.customer_of("c@example.com", &[project]).await;
    let kind = ticket_option(&mut admin, "types", "General request").await;
    let body = json!({ "type_id": kind["id"], "project_id": project, "subject": "Help" });
    let raised = customer.post("/api/customer-tickets", body).await;
    let id = id_of(&raised.expect(201));

    let path = format!("/api/customer-tickets/{id}/replies");
    let replies = customer.get(&path).await.expect(200).to_string();
    assert!(replies.contains("Thank you. We look at Acme."), "{replies}");
    assert!(!replies.contains("Secret name") && !replies.contains("Only for us"));
    // An automatic reply is no answer from a person.
    let now = ticket(&mut admin, id).await;
    assert_eq!(now["awaits_reply"], true);
    assert!(now["times"]["first_replied_at"].is_null());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_rule_at_the_start_looks_at_other_links(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let project = add_project(&mut admin, "Acme").await;
    let location = add_location(&mut admin, project, "Kochi").await;
    let mut details = ticket_details(&mut admin, "Link down", "No internet").await;
    details["priority_id"] = ticket_option(&mut admin, "priorities", "Low").await["id"].clone();
    details["location_id"] = json!(location);
    let alone = id_of(
        &admin
            .post("/api/tickets", details.clone())
            .await
            .expect(201),
    );
    assert_eq!(ticket(&mut admin, alone).await["priority_name"], "High");
    add_live_link(&mut admin, location).await;
    let helped = id_of(&admin.post("/api/tickets", details).await.expect(201));
    let helped = ticket(&mut admin, helped).await;
    assert_eq!(helped["priority_name"], "Low");
    assert_eq!(helped["other_link_works"], true);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_rule_tells_colleagues_and_says_so(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut lead = app
        .signed_in_with("lead@example.com", &["tickets.view", "tickets.edit"])
        .await;
    let kind = ticket_option(&mut admin, "types", "General request").await;
    let team = &kind["default_team_id"];
    join(&app, team, "lead@example.com", "lead").await;
    let tell = json!({ "actions": [
        { "kind": "notify", "leads_of": team, "text": "{ticket} needs you" },
        { "kind": "notify", "leads_of": null, "assignees": true, "text": "Look" },
    ]});
    add_rule(&mut admin, "Tell", "created", tell).await;
    let id = add_ticket(&mut admin, "General request", "Hello").await;
    let code = ticket(&mut admin, id).await["code"].clone();
    let text = format!("{} needs you", code.as_str().unwrap());
    let done = deeds(&mut admin, id).await;
    assert!(done[0].1.ends_with(&format!(": {text}")), "{done:?}");
    assert_eq!(done.len(), 1, "nobody works on it yet: {done:?}");
    services::alerts::run_alerts(&app.ctx).await.unwrap();
    let alerts = lead.get("/api/alerts").await.expect(200).to_string();
    assert!(alerts.contains(&text), "{alerts}");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rules_are_checked_and_need_their_permission(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let rule = |action: Value| json!({ "name": "Test", "is_active": true, "trigger": "created", "actions": [action] });
    for wrong in [
        json!({ "kind": "priority", "priority_id": Uuid::nil() }),
        json!({ "kind": "assign", "user_ids": [Uuid::nil()] }),
        json!({ "kind": "team", "team_id": Uuid::nil() }),
        json!({ "kind": "note", "text": "{password}" }),
        json!({ "kind": "notify", "text": "Look" }),
    ] {
        admin
            .post("/api/ticket-rules", rule(wrong))
            .await
            .expect(422);
    }
    let fine = rule(json!({ "kind": "note", "text": "Fine" }));
    let mut agent = app
        .signed_in_with("agent@example.com", &["tickets.view", "tickets.edit"])
        .await;
    agent.get("/api/ticket-rules").await.expect(403);
    agent.post("/api/ticket-rules", fine).await.expect(403);
    let mut customer = app.customer_of("c@example.com", &[]).await;
    customer.get("/api/ticket-rules").await.expect(403);
}
