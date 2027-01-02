//! An API with its own database and an inbox that can be inspected.

use std::sync::Arc;

use api::{AppState, HttpSettings, build_router};
use axum::Router;
use common::security::SecretBox;
use domain::{access::Portal, roles::RoleInput, sessions::SessionPolicy, users::UserInput};
use integrations::{
    files::MemoryStore,
    mail::{MemoryInbox, MemoryMailer},
    ping::MemoryPinger,
};
use services::AppContext;
use sqlx::PgPool;
use uuid::Uuid;

use super::TestClient;

/// Password of every user made by [`TestApp::add_user`].
pub const PASSWORD: &str = "a perfectly fine password";

/// The API under test.
pub struct TestApp {
    /// Its database.
    pub pool: PgPool,
    /// Every email it "sent".
    pub mailer: Arc<MemoryMailer>,
    /// The mailbox that it reads.
    pub inbox: Arc<MemoryInbox>,
    /// Content of every uploaded file.
    pub files: Arc<MemoryStore>,
    /// Decides which addresses answer pings.
    pub pinger: Arc<MemoryPinger>,
    /// What the services work with.
    pub ctx: AppContext,
    router: Router,
    origin: String,
}

impl TestApp {
    /// Builds the API on a database prepared by `#[sqlx::test]`.
    pub fn new(pool: PgPool) -> Self {
        Self::at(pool, "http://app.test")
    }

    /// The same, served at another address, such as this computer's.
    pub fn at(pool: PgPool, origin: &str) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let inbox = Arc::new(MemoryInbox::default());
        let files = Arc::new(MemoryStore::default());
        let pinger = Arc::new(MemoryPinger::default());
        let state = AppState {
            http: HttpSettings {
                app_origin: origin.to_owned(),
                cookie_secure: false,
                trusted_proxy_hops: 1,
            },
            ctx: AppContext {
                pool: pool.clone(),
                mailer: mailer.clone(),
                inbox: Some(inbox.clone()),
                files: files.clone(),
                pinger: pinger.clone(),
                app_origin: origin.to_owned(),
                secret_box: SecretBox::from_hex(&"a1".repeat(32)).unwrap(),
                session_policy: SessionPolicy::new(24, 30),
            },
        };
        Self {
            pool,
            mailer,
            inbox,
            files,
            pinger,
            ctx: state.ctx.clone(),
            router: build_router(state),
            origin: origin.to_owned(),
        }
    }

    /// A visitor who is not logged in.
    pub fn visitor(&self) -> TestClient {
        let mut client = TestClient::new(self.router.clone());
        client.origin.clone_from(&self.origin);
        client
    }

    /// Finds a preset role.
    pub async fn role_id(&self, name: &str) -> Uuid {
        sqlx::query_scalar("SELECT id FROM roles WHERE name = $1")
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Adds a role with exactly these permissions.
    pub async fn add_role(&self, name: &str, permissions: &[&str]) -> Uuid {
        let keys: Vec<String> = permissions.iter().map(|key| (*key).to_owned()).collect();
        let input = RoleInput::new(name, "", &keys, Portal::Operations).unwrap();
        let id = Uuid::now_v7();
        let mut conn = self.pool.acquire().await.unwrap();
        db::roles::insert(&mut conn, id, Portal::Operations, &input)
            .await
            .unwrap();
        id
    }

    /// Adds an active user with [`PASSWORD`].
    pub async fn add_user(&self, email: &str, role_id: Uuid) -> Uuid {
        let input =
            UserInput::new(email, "Test Person", true, vec![role_id], vec![], vec![]).unwrap();
        let hash = common::security::hash_password(PASSWORD).unwrap();
        let id = Uuid::now_v7();
        let mut conn = self.pool.acquire().await.unwrap();
        db::users::insert(&mut conn, id, &input, &hash)
            .await
            .unwrap();
        db::users::set_password(&mut conn, id, &hash, false)
            .await
            .unwrap();
        id
    }

    /// Adds a user with a new role and logs them in.
    pub async fn signed_in_with(&self, email: &str, permissions: &[&str]) -> TestClient {
        let role_id = self
            .add_role(&format!("Role of {email}"), permissions)
            .await;
        self.add_user(email, role_id).await;
        self.logged_in(email).await
    }

    /// Adds a customer who can see the given projects, and logs them in.
    pub async fn customer_of(&self, email: &str, project_ids: &[Uuid]) -> TestClient {
        let id = self.add_user(email, self.role_id("Customer").await).await;
        for project_id in project_ids {
            sqlx::query("INSERT INTO user_projects (user_id, project_id) VALUES ($1, $2)")
                .bind(id)
                .bind(project_id)
                .execute(&self.pool)
                .await
                .unwrap();
        }
        self.logged_in(email).await
    }

    /// Adds an Admin and logs them in.
    pub async fn admin(&self) -> TestClient {
        self.add_user("admin@example.com", self.role_id("Admin").await)
            .await;
        self.logged_in("admin@example.com").await
    }

    /// Logs in an existing user on a new device.
    pub async fn logged_in(&self, email: &str) -> TestClient {
        let mut client = self.visitor();
        client.login(email, PASSWORD).await.expect(200);
        client
    }
}
