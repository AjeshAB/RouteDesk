//! Sharing out the tickets of a team.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, add_ticket, join, ticket_option};

/// Chooses how the team of general requests shares out its tickets.
async fn share(client: &mut TestClient, sharing: &str) -> Value {
    let kind = ticket_option(client, "types", "General request").await;
    let id = kind["default_team_id"].clone();
    let path = format!("/api/teams/{}", id.as_str().unwrap());
    let mut team = client.get(&path).await.expect(200);
    team["sharing"] = json!(sharing);
    let team = client.put(&path, team).await.expect(200);
    assert_eq!(team["sharing"], sharing);
    id
}

/// Raises a ticket and returns the name of who got it.
async fn next(client: &mut TestClient) -> Option<String> {
    let id = add_ticket(client, "General request", "Hello").await;
    let ticket = client.get(&format!("/api/tickets/{id}")).await.expect(200);
    Some(ticket["assignees"][0]["id"].as_str()?.to_owned())
}

/// Two employees and a lead.
async fn fill(app: &TestApp, team: &Value) -> (Uuid, Uuid) {
    for email in ["a@example.com", "b@example.com", "lead@example.com"] {
        app.signed_in_with(email, &["tickets.view"]).await;
    }
    join(app, team, "lead@example.com", "lead").await;
    (
        join(app, team, "a@example.com", "employee").await,
        join(app, team, "b@example.com", "employee").await,
    )
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tickets_go_round_and_skip_who_is_away(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let team = share(&mut admin, "in_turn").await;
    let (a, b) = fill(&app, &team).await;
    let mut got = Vec::new();
    for _ in 0..4 {
        got.push(next(&mut admin).await.unwrap());
    }
    assert_eq!(got[0], got[2]);
    assert_eq!(got[1], got[3]);
    got.sort();
    got.dedup();
    let mut both = [a.to_string(), b.to_string()];
    both.sort();
    assert_eq!(got, both);

    let away = json!({ "is_away": true, "back_at": null });
    let path = format!("/api/staff/{a}/absence");
    admin.put(&path, away).await.expect(200);
    for _ in 0..2 {
        assert_eq!(next(&mut admin).await, Some(b.to_string()));
    }
    let members = format!("/api/teams/{}/members", team.as_str().unwrap());
    let members = admin.get(&members).await.expect(200);
    let is_away = |member: &&Value| member["absence"]["is_away"] == true;
    assert_eq!(
        members.as_array().unwrap().iter().filter(is_away).count(),
        1
    );
    admin
        .put(
            &format!("/api/staff/{b}/absence"),
            json!({ "is_away": true }),
        )
        .await
        .expect(200);
    assert_eq!(next(&mut admin).await, None);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn tickets_go_to_who_has_the_fewest(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let team = share(&mut admin, "by_hand").await;
    let (a, b) = fill(&app, &team).await;
    assert_eq!(next(&mut admin).await, None);
    for _ in 0..2 {
        let id = add_ticket(&mut admin, "General request", "For A").await;
        let path = format!("/api/tickets/{id}/assignees");
        let body = json!({ "user_ids": [a] });
        admin.put(&path, body).await.expect(200);
    }
    share(&mut admin, "fewest_open").await;
    for _ in 0..2 {
        assert_eq!(next(&mut admin).await, Some(b.to_string()));
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn everyone_decides_about_their_own_absence_only(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut person = app.signed_in_with("a@example.com", &["tickets.view"]).await;
    app.signed_in_with("b@example.com", &["tickets.view"]).await;
    let id_of = async |email: &str| -> Uuid {
        sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
            .bind(email)
            .fetch_one(&app.pool)
            .await
            .unwrap()
    };
    let (me, other) = (id_of("a@example.com").await, id_of("b@example.com").await);
    let away = json!({ "is_away": true, "back_at": "2999-01-01T00:00:00Z" });
    let mine = format!("/api/staff/{me}/absence");
    person.put(&mine, away.clone()).await.expect(200);
    assert_eq!(person.get(&mine).await.expect(200)["is_away"], true);
    let past = json!({ "is_away": true, "back_at": "2020-01-01T00:00:00Z" });
    person.put(&mine, past).await.expect(422);
    let theirs = format!("/api/staff/{other}/absence");
    person.put(&theirs, away.clone()).await.expect(403);
    let mut customer = app.customer_of("c@example.com", &[]).await;
    let customer_id = id_of("c@example.com").await;
    let path = format!("/api/staff/{customer_id}/absence");
    customer.put(&path, away).await.expect(403);
}
