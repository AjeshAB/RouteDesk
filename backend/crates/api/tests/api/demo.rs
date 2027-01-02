//! The demo data: a login for every role, customers with sites, and a day of
//! monitoring, added as many times as asked without doubling anything.

use domain::demo::{DEMO_ADMIN_EMAIL, DEMO_PASSWORD, customer_email};
use serde_json::Value;
use services::demo::seed_demo;
use sqlx::PgPool;

use crate::support::TestApp;

/// How many users, projects, links and checks there are.
async fn counts(app: &TestApp) -> (i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM projects),
                (SELECT count(*) FROM links), (SELECT count(*) FROM link_checks)",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn adds_everything_once(pool: PgPool) {
    let app = TestApp::new(pool);
    let first = seed_demo(&app.ctx).await.unwrap();
    assert!(first.admin_is_new);
    assert_eq!(first.new_projects, 5);
    assert!(first.new_checks > 0);
    assert!(first.people.iter().all(|person| person.is_new));

    let roles: Vec<String> = sqlx::query_scalar("SELECT name FROM roles WHERE NOT is_protected")
        .fetch_all(&app.pool)
        .await
        .unwrap();
    for role in &roles {
        assert!(
            first.people.iter().any(|person| &person.role == role),
            "nobody for {role}"
        );
    }

    let before = counts(&app).await;
    let second = seed_demo(&app.ctx).await.unwrap();
    assert!(!second.admin_is_new);
    assert_eq!(
        (second.new_projects, second.new_links, second.new_checks),
        (0, 0, 0)
    );
    assert!(second.people.iter().all(|person| !person.is_new));
    assert_eq!(counts(&app).await, before);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn the_wall_and_the_portals_show_the_demo(pool: PgPool) {
    let app = TestApp::at(pool, "http://localhost:3000");
    seed_demo(&app.ctx).await.unwrap();

    let mut admin = app.visitor();
    admin
        .login(DEMO_ADMIN_EMAIL, DEMO_PASSWORD)
        .await
        .expect(200);
    let wall = admin.get("/api/noc-wall").await.expect(200);
    for status in ["down", "weak", "up"] {
        assert!(wall[status].as_i64().unwrap() > 0, "no link is {status}");
    }

    // A customer sees their own project and nothing else.
    let mut customer = app.visitor();
    customer
        .login(&customer_email("Kayal Retail"), DEMO_PASSWORD)
        .await
        .expect(200);
    let projects = customer.get("/api/projects").await.expect(200);
    let names: Vec<&str> = projects["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|project| project["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Kayal Retail"]);
    let wall: Value = customer.get("/api/noc-wall").await.expect(403);
    assert!(wall["message"].is_string());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn demo_logins_are_refused_on_a_real_site(pool: PgPool) {
    let app = TestApp::new(pool);
    seed_demo(&app.ctx).await.unwrap();

    // The password is public, so anyone could log in with it.
    let error = app
        .visitor()
        .login(DEMO_ADMIN_EMAIL, DEMO_PASSWORD)
        .await
        .expect(403);
    assert!(error["message"].as_str().unwrap().contains("this computer"));
    let mut customer = app.visitor();
    customer
        .login(&customer_email("Kayal Retail"), DEMO_PASSWORD)
        .await
        .expect(403);
    customer.get("/api/auth/me").await.expect(401);
}
