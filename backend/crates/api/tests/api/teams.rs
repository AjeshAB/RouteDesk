//! Teams, and the access that comes with them.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{TestApp, TestClient, id_of};

/// Everything a team manager needs, without being an Admin.
const TEAM_MANAGER: &[&str] = &[
    "teams.create",
    "teams.edit",
    "teams.manage_members",
    "users.create",
    "users.edit",
];

fn team(name: &str, lead_role: Option<Uuid>, employee_role: Option<Uuid>) -> Value {
    json!({
        "name": name, "description": "", "is_active": true,
        "lead_role_id": lead_role, "employee_role_id": employee_role,
    })
}

fn user(email: &str, roles: &[Uuid], teams: &Value) -> Value {
    json!({
        "email": email, "full_name": "Asha", "is_active": true,
        "role_ids": roles, "teams": teams,
    })
}

/// Finds one of the teams that RouteDesk starts with.
async fn preset(admin: &mut TestClient, name: &str) -> Value {
    let teams = admin.get("/api/teams").await.expect(200);
    let found = teams.as_array().unwrap().iter().find(|t| t["name"] == name);
    found.unwrap().clone()
}

/// What a signed-in person may do.
async fn permissions(client: &mut TestClient) -> Vec<String> {
    let me = client.get("/api/auth/me").await.expect(200);
    serde_json::from_value(me["permissions"].clone()).unwrap()
}

fn member_path(team: &Value, user_id: Uuid) -> String {
    format!("/api/teams/{}/members/{user_id}", id_of(team))
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn four_teams_exist_from_the_start(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let teams = admin.get("/api/teams").await.expect(200);
    let found: Vec<_> = teams
        .as_array()
        .unwrap()
        .iter()
        .map(|team| {
            (
                team["name"].as_str().unwrap(),
                team["lead_role_name"].as_str().unwrap(),
                team["employee_role_name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("Delivery", "Delivery lead", "Delivery employee"),
            ("Feasibility", "Feasibility lead", "Feasibility employee"),
            ("Network", "Network lead", "Network employee"),
            ("Sales", "Sales lead", "Sales employee"),
        ]
    );
}

/// The migration before the one that gives the first teams neutral names.
const BEFORE_NEUTRAL_NAMES: i64 = 39;

#[sqlx::test(migrations = false)]
async fn an_installation_in_use_keeps_its_team_names(pool: PgPool) {
    db::MIGRATOR
        .run_to(BEFORE_NEUTRAL_NAMES, &pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO users (id, email, full_name, password_hash)
         VALUES (gen_random_uuid(), 'asha@example.com', 'Asha', '')",
    )
    .execute(&pool)
    .await
    .unwrap();
    db::MIGRATOR.run(&pool).await.unwrap();

    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM teams ORDER BY name")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        names,
        [
            "Delivery Masters",
            "Feasibility Challengers",
            "Network Warriors",
            "Sales Team"
        ]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn access_follows_the_position_at_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let network = preset(&mut admin, "Network").await;
    let plain = app.add_role("Plain", &["dashboard.view"]).await;
    let id = app.add_user("asha@example.com", plain).await;
    let mut asha = app.logged_in("asha@example.com").await;
    assert_eq!(permissions(&mut asha).await, ["dashboard.view"]);

    let path = member_path(&network, id);
    let members = admin
        .put(&path, json!({ "position": "employee" }))
        .await
        .expect(200);
    assert_eq!(members[0]["position"], "employee");
    let held = permissions(&mut asha).await;
    assert!(held.contains(&"tickets.edit".to_owned()));
    assert!(!held.contains(&"tickets.assign".to_owned()));

    admin
        .put(&path, json!({ "position": "lead" }))
        .await
        .expect(200);
    assert!(
        permissions(&mut asha)
            .await
            .contains(&"tickets.assign".to_owned())
    );

    // The role counts for filters and for the number of people who have it.
    let lead = app.role_id("Network lead").await;
    let found = admin
        .get(&format!("/api/users?role_id={lead}"))
        .await
        .expect(200);
    assert_eq!(found["total"], 1);
    let found = admin
        .get(&format!("/api/users?team_id={}", id_of(&network)))
        .await
        .expect(200);
    assert_eq!(found["items"][0]["teams"][0]["position"], "lead");

    admin.delete(&path).await.expect(204);
    assert_eq!(permissions(&mut asha).await, ["dashboard.view"]);

    // Both histories tell the story.
    for (kind, record) in [("team", id_of(&network)), ("user", id)] {
        let history = admin
            .get(&format!(
                "/api/history?entity_type={kind}&entity_id={record}"
            ))
            .await
            .expect(200);
        assert_eq!(history["total"], 3, "{kind}");
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_user_can_start_with_only_a_team(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let sales = preset(&mut admin, "Sales").await;
    let customer = app.role_id("Customer").await;
    let place = json!([{ "team_id": sales["id"], "position": "lead" }]);

    let created = admin
        .post("/api/users", user("asha@example.com", &[], &place))
        .await
        .expect(201);
    assert_eq!(created["user"]["teams"][0]["name"], "Sales");
    let id = id_of(&created["user"]);

    // Leaving would take away the only role.
    admin.delete(&member_path(&sales, id)).await.expect(409);
    let path = format!("/api/users/{id}");
    admin
        .put(&path, user("asha@example.com", &[], &json!([])))
        .await
        .expect(422);
    let mut without_role = team("Sales", None, None);
    admin
        .put(
            &format!("/api/teams/{}", id_of(&sales)),
            without_role.clone(),
        )
        .await
        .expect(409);
    without_role["name"] = json!("Helpers");
    let helpers = admin.post("/api/teams", without_role).await.expect(201);
    let no_role = json!([{ "team_id": helpers["id"], "position": "lead" }]);
    let error = admin
        .post("/api/users", user("b@example.com", &[], &no_role))
        .await
        .expect(422);
    assert!(error["fields"]["role_ids"].is_string());

    // Teams are for staff.
    let error = admin
        .post("/api/users", user("c@example.com", &[customer], &place))
        .await
        .expect(422);
    assert!(error["fields"]["teams"].is_string());
    let customer_id = app.add_user("d@example.com", customer).await;
    admin
        .put(
            &member_path(&sales, customer_id),
            json!({ "position": "employee" }),
        )
        .await
        .expect(409);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn teams_can_be_added_changed_and_switched_off(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let staff = app.role_id("Staff").await;
    let id = app.add_user("asha@example.com", staff).await;

    let created = admin
        .post("/api/teams", team(" Night Owls ", Some(staff), None))
        .await
        .expect(201);
    assert_eq!(created["name"], "Night Owls");
    admin
        .post("/api/teams", team("NIGHT owls", None, None))
        .await
        .expect(422);
    for role in ["Admin", "Customer"] {
        let role = app.role_id(role).await;
        let error = admin
            .post("/api/teams", team("Other", Some(role), None))
            .await
            .expect(422);
        assert!(error["fields"]["lead_role_id"].is_string());
    }
    let extra = app.add_role("Extra", &["users.view"]).await;
    let path = format!("/api/teams/{}", id_of(&created));
    admin
        .put(&path, team("Night Owls", Some(extra), None))
        .await
        .expect(200);
    // A role that a team gives stays.
    admin
        .delete(&format!("/api/roles/{extra}"))
        .await
        .expect(409);

    let member = member_path(&created, id);
    let as_lead = json!({ "position": "lead" });
    admin.put(&member, as_lead.clone()).await.expect(200);
    let mut off = team("Night Owls", Some(extra), None);
    off["is_active"] = json!(false);
    admin.put(&path, off.clone()).await.expect(409);
    admin.delete(&member).await.expect(204);
    admin.put(&path, off).await.expect(200);
    admin.put(&member, as_lead).await.expect(409);
    let place = json!([{ "team_id": created["id"], "position": "lead" }]);
    admin
        .post("/api/users", user("b@example.com", &[staff], &place))
        .await
        .expect(422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn team_managers_cannot_reach_beyond_their_own_access(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut admin = app.admin().await;
    let mut manager = app
        .signed_in_with("manager@example.com", TEAM_MANAGER)
        .await;
    let manager_id = id_of(&manager.get("/api/auth/me").await.expect(200));
    let network = preset(&mut admin, "Network").await;
    let staff = app.role_id("Staff").await;
    let small = app.add_role("Small", &["users.view"]).await;
    let asha = app.add_user("asha@example.com", small).await;
    let as_lead = json!({ "position": "lead" });

    // By way of a team, its roles, or the user form.
    manager
        .put(&member_path(&network, asha), as_lead.clone())
        .await
        .expect(403);
    manager
        .post("/api/teams", team("Mine", Some(staff), None))
        .await
        .expect(403);
    let place = json!([{ "team_id": network["id"], "position": "lead" }]);
    manager
        .post("/api/users", user("b@example.com", &[small], &place))
        .await
        .expect(403);

    let mine = manager
        .post("/api/teams", team("Mine", Some(small), None))
        .await
        .expect(201);
    manager
        .put(&member_path(&mine, asha), as_lead.clone())
        .await
        .expect(200);
    // Nor for themselves, even within what they have.
    manager
        .put(&member_path(&mine, manager_id), as_lead.clone())
        .await
        .expect(403);

    // Someone with more access is out of reach, also through the team's roles.
    let ravi = app.add_user("ravi@example.com", staff).await;
    manager
        .put(&member_path(&mine, ravi), as_lead.clone())
        .await
        .expect(403);
    admin
        .put(&member_path(&mine, ravi), as_lead.clone())
        .await
        .expect(200);
    manager
        .put(
            &format!("/api/teams/{}", id_of(&mine)),
            team("Mine", None, None),
        )
        .await
        .expect(403);

    // Admins may put themselves in a team, because it gives them nothing new.
    let admin_id = id_of(&admin.get("/api/auth/me").await.expect(200));
    admin
        .put(&member_path(&network, admin_id), as_lead)
        .await
        .expect(200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn viewing_does_not_allow_changing(pool: PgPool) {
    let app = TestApp::new(pool);
    let mut viewer = app.signed_in_with("v@example.com", &["teams.view"]).await;
    let mut outsider = app
        .signed_in_with("o@example.com", &["dashboard.view"])
        .await;
    let network = preset(&mut viewer, "Network").await;
    let path = format!("/api/teams/{}", id_of(&network));

    viewer.get(&path).await.expect(200);
    viewer.get(&format!("{path}/members")).await.expect(200);
    viewer
        .post("/api/teams", team("X", None, None))
        .await
        .expect(403);
    viewer.put(&path, team("X", None, None)).await.expect(403);
    let member = member_path(&network, Uuid::nil());
    viewer
        .put(&member, json!({ "position": "lead" }))
        .await
        .expect(403);
    viewer.delete(&member).await.expect(403);
    for hidden in ["/api/teams", &path, &format!("{path}/members")] {
        outsider.get(hidden).await.expect(403);
    }
}
