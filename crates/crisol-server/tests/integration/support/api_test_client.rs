use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::ApiAnswer;

/// Sends requests to a server's router as the web client does: JSON calls
/// with the session cookie, and the login that gets it.
#[derive(Clone)]
pub(crate) struct ApiTestClient {
    pub(crate) router: Router,
}

impl ApiTestClient {
    const BOUNDARY: &'static str = "crisol-test-boundary";

    pub(crate) fn new(router: Router) -> Self {
        Self { router }
    }

    pub(crate) async fn send(&self, request: Request<Body>) -> ApiAnswer {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec();
        ApiAnswer {
            status,
            headers,
            body,
        }
    }

    /// A JSON call: its status, its JSON body and the cookie it sets.
    pub(crate) async fn call(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value, Option<String>) {
        let answer = self
            .send(Self::request(method, path, cookie, body, &[]))
            .await;
        (answer.status, answer.json(), answer.cookie())
    }

    /// A JSON call with extra headers, answered whole.
    pub(crate) async fn exchange(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
        headers: &[(&str, &str)],
    ) -> ApiAnswer {
        self.send(Self::request(method, path, cookie, body, headers))
            .await
    }

    /// A multipart POST with text fields and `(file name, bytes)` files.
    pub(crate) async fn upload(
        &self,
        path: &str,
        cookie: &str,
        fields: &[(&str, &str)],
        files: &[(&str, &[u8])],
    ) -> ApiAnswer {
        let mut body = Vec::new();
        for (name, value) in fields {
            body.extend_from_slice(
                format!(
                    "--{}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n",
                    Self::BOUNDARY
                )
                .as_bytes(),
            );
        }
        for (file_name, content) in files {
            body.extend_from_slice(
                format!(
                    "--{}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n",
                    Self::BOUNDARY
                )
                .as_bytes(),
            );
            body.extend_from_slice(content);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{}--\r\n", Self::BOUNDARY).as_bytes());
        let request = Request::builder()
            .method("POST")
            .uri(path)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={}", Self::BOUNDARY),
            )
            .header(header::COOKIE, cookie)
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }

    /// A JSON call seen as another user (`X-Crisol-Simulate-User`).
    pub(crate) async fn call_simulating(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        user_id: i64,
        body: Value,
    ) -> (StatusCode, Value) {
        let user = user_id.to_string();
        let headers = [("x-crisol-simulate-user", user.as_str())];
        let answer = self
            .send(Self::request(method, path, Some(cookie), body, &headers))
            .await;
        (answer.status, answer.json())
    }

    /// Logs in and answers the session cookie.
    pub(crate) async fn login(&self, login: &str, password: &str) -> String {
        let (status, _, cookie) = self
            .call(
                "POST",
                "/api/v1/session/login",
                None,
                json!({ "login": login, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        cookie.expect("session cookie")
    }

    fn request(
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
        headers: &[(&str, &str)],
    ) -> Request<Body> {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let body = if method == "GET" {
            Body::empty()
        } else {
            Body::from(body.to_string())
        };
        request.body(body).unwrap()
    }
}
