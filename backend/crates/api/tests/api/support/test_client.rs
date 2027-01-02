//! A small stand-in for a browser: sends JSON and remembers its cookies.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, header},
};
use serde_json::{Value, json};
use tower::ServiceExt;

/// One device.
pub struct TestClient {
    router: Router,
    /// Name and value of each cookie that the API set, as a browser keeps them.
    cookies: Vec<(String, String)>,
    /// IP address the requests appear to come from.
    pub ip: String,
    /// Origin the requests claim to come from.
    pub origin: String,
}

/// An answer from the API.
#[derive(Debug)]
pub struct TestResponse {
    /// HTTP status.
    pub status: u16,
    /// JSON body, or null if there was none.
    pub body: Value,
    /// Body as it came, for files.
    pub bytes: Vec<u8>,
}

impl TestResponse {
    /// Fails the test unless the status is as expected. Returns the body.
    #[track_caller]
    pub fn expect(self, status: u16) -> Value {
        assert_eq!(self.status, status, "unexpected answer: {}", self.body);
        self.body
    }
}

impl TestClient {
    pub(super) fn new(router: Router) -> Self {
        Self {
            router,
            cookies: Vec::new(),
            ip: "203.0.113.1".to_owned(),
            origin: "http://app.test".to_owned(),
        }
    }

    /// Sends a request. Pass `Value::Null` for no body.
    pub async fn send(&mut self, method: &str, path: &str, body: Value) -> TestResponse {
        let (body, content_type) = if body.is_null() {
            (Body::empty(), None)
        } else {
            (Body::from(body.to_string()), Some("application/json"))
        };
        self.send_body(method, path, body, content_type).await
    }

    /// Sends a file as the whole body.
    pub async fn post_file(&mut self, path: &str, file: Vec<u8>) -> TestResponse {
        let content_type = Some("application/octet-stream");
        self.send_body("POST", path, Body::from(file), content_type)
            .await
    }

    async fn send_body(
        &mut self,
        method: &str,
        path: &str,
        body: Body,
        content_type: Option<&str>,
    ) -> TestResponse {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::ORIGIN, &self.origin)
            .header("x-forwarded-for", &self.ip);
        if !self.cookies.is_empty() {
            let cookie: Vec<String> = self
                .cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect();
            request = request.header(header::COOKIE, cookie.join("; "));
        }
        if let Some(content_type) = content_type {
            request = request.header(header::CONTENT_TYPE, content_type);
        }

        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        for cookie in response.headers().get_all(header::SET_COOKIE) {
            let pair = cookie.to_str().unwrap().split(';').next().unwrap();
            let (name, value) = pair.split_once('=').unwrap();
            self.cookies.retain(|(kept, _)| kept != name);
            // An empty value with no lifetime left is how a cookie is removed.
            if !value.is_empty() {
                self.cookies.push((name.to_owned(), value.to_owned()));
            }
        }
        let status = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        TestResponse {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            bytes: bytes.to_vec(),
        }
    }

    /// Sends a GET request.
    pub async fn get(&mut self, path: &str) -> TestResponse {
        self.send("GET", path, Value::Null).await
    }

    /// Sends a POST request.
    pub async fn post(&mut self, path: &str, body: Value) -> TestResponse {
        self.send("POST", path, body).await
    }

    /// Sends a PUT request.
    pub async fn put(&mut self, path: &str, body: Value) -> TestResponse {
        self.send("PUT", path, body).await
    }

    /// Sends a DELETE request.
    pub async fn delete(&mut self, path: &str) -> TestResponse {
        self.send("DELETE", path, Value::Null).await
    }

    /// Logs in.
    pub async fn login(&mut self, email: &str, password: &str) -> TestResponse {
        self.post(
            "/api/auth/login",
            json!({ "email": email, "password": password }),
        )
        .await
    }
}
