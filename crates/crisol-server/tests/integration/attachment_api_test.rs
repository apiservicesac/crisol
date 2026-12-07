use std::io::Cursor;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use crisol_core::{Domain, DomainParser, FieldValues};
use crisol_loader::{ModuleInstaller, TranslationCatalog};
use crisol_module_base::BaseModule;
use crisol_orm::{DiskAttachmentStore, Environment, Module, RegistryHandle, SearchOptions};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use http_body_util::BodyExt;
use image::{DynamicImage, ImageFormat, RgbImage};
use serde_json::{Value, json};
use tower::ServiceExt;

/// A server on a fresh database with base, the administrator and `demo`,
/// an internal user who may manage contacts.
struct TestServer {
    router: Router,
    _database: TestDatabase,
}

/// A response: status, headers and body bytes.
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }

    fn header(&self, name: header::HeaderName) -> &str {
        self.headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }
}

impl TestServer {
    const MAX_UPLOAD: usize = 64 * 1024;
    const BOUNDARY: &'static str = "crisol-test-boundary";
    /// `base` installed with a demo internal user, both users with passwords.
    const TEMPLATE: &'static str = "server_attachments";

    async fn start(name: &str) -> Self {
        let modules: Vec<&dyn Module> = vec![&BaseModule];
        let template = DatabaseTemplate::prepare(Self::TEMPLATE, async |pool: &sqlx::PgPool| {
            let registry = TestDatabase::registry_of(&modules, &[BaseModule::NAME]);
            let mut environment = Environment::begin(registry, pool).await.unwrap();
            ModuleInstaller::install(&mut environment, &modules)
                .await
                .unwrap();
            let group_domain = DomainParser::parse(&json!([
                ["module", "=", "base"],
                ["name", "in", ["group_user", "group_partner_manager"]]
            ]))
            .unwrap();
            let groups: Vec<i64> = environment
                .search_read(
                    "ir.model.data",
                    &group_domain,
                    &["res_id"],
                    &SearchOptions::new(),
                )
                .await
                .unwrap()
                .iter()
                .filter_map(|row| row.get("res_id").and_then(crisol_core::Value::as_integer))
                .collect();
            let company = environment
                .search("res.company", &Domain::all(), &SearchOptions::new())
                .await
                .unwrap()
                .ids()[0];
            environment
                .create(
                    "res.users",
                    vec![
                        FieldValues::new()
                            .with("name", "Demo")
                            .with("login", "demo")
                            .with("company_id", company)
                            .with("company_ids", crisol_core::Value::Ids(vec![company]))
                            .with("group_ids", crisol_core::Value::Ids(groups)),
                    ],
                )
                .await
                .unwrap();
            Authenticator::set_password(&mut environment, "admin", "admin-password")
                .await
                .unwrap();
            Authenticator::set_password(&mut environment, "demo", "demo-password")
                .await
                .unwrap();
            environment.commit().await.unwrap();
        })
        .await;
        let database =
            TestDatabase::from_template(&template, name, &modules, &[BaseModule::NAME]).await;
        let translations = Arc::new(TranslationCatalog::from_modules(&modules).unwrap());
        let directory = std::env::temp_dir().join(format!("crisol_{}", database.name()));
        let _ = std::fs::remove_dir_all(&directory);
        let store = Arc::new(DiskAttachmentStore::new(directory));
        let state = ServerState {
            registry: RegistryHandle::new(database.registry.clone()),
            modules: Arc::new(vec![Arc::new(BaseModule)]),
            pool: database.pool.clone(),
            translations,
            secure_cookie: false,
            permissions: PermissionEngine::new(),
            attachment_store: store,
            pdf_engine: None,
            max_upload_bytes: Self::MAX_UPLOAD,
            attempts: Arc::new(AttemptLimiter::new()),
            trusted_proxies: Arc::new(Vec::new()),
            statistics: Arc::new(RequestStatistics::default()),
            field_labels: Arc::new(FieldLabelCache::default()),
        };
        Self {
            router: CrisolServer::router(state, None),
            _database: database,
        }
    }

    async fn send(&self, request: Request<Body>) -> Answer {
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
        Answer {
            status,
            headers,
            body,
        }
    }

    async fn json(&self, path: &str, cookie: &str, body: Value) -> Answer {
        let request = Request::builder()
            .method("POST")
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    async fn get(&self, path: &str, cookie: Option<&str>, if_none_match: Option<&str>) -> Answer {
        let mut request = Request::builder().method("GET").uri(path);
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        if let Some(etag) = if_none_match {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        self.send(request.body(Body::empty()).unwrap()).await
    }

    /// A multipart POST with text fields and `(file name, bytes)` files.
    async fn upload(
        &self,
        path: &str,
        cookie: &str,
        fields: &[(&str, &str)],
        files: &[(&str, &[u8])],
    ) -> Answer {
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

    async fn login(&self, login: &str, password: &str) -> String {
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/session/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "login": login, "password": password }).to_string(),
            ))
            .unwrap();
        let answer = self.send(request).await;
        assert_eq!(answer.status, StatusCode::OK);
        answer
            .header(header::SET_COOKIE)
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    }

    async fn create(&self, cookie: &str, model: &str, values: Value) -> i64 {
        let answer = self
            .json(
                &format!("/api/v1/models/{model}/create"),
                cookie,
                json!({ "values": values }),
            )
            .await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json());
        answer.json()["id"].as_i64().unwrap()
    }
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(width, height, image::Rgb([1, 2, 3])));
    let mut output = Cursor::new(Vec::new());
    image.write_to(&mut output, ImageFormat::Png).unwrap();
    output.into_inner()
}

#[tokio::test]
async fn uploads_are_stored_sniffed_and_served_with_caching() {
    let server = TestServer::start("api_attachment_upload").await;
    let admin = server.login("admin", "admin-password").await;
    let demo = server.login("demo", "demo-password").await;
    let partner = server
        .create(&admin, "res.partner", json!({ "name": "Acme" }))
        .await;
    let partner_text = partner.to_string();
    let uploaded = server
        .upload(
            "/api/v1/attachments",
            &demo,
            &[("res_model", "res.partner"), ("res_id", &partner_text)],
            &[
                ("contract.pdf", b"%PDF-1.7 contract"),
                ("page.png", b"<html><script>alert(1)</script></html>"),
            ],
        )
        .await;
    assert_eq!(uploaded.status, StatusCode::OK, "{}", uploaded.json());
    let attachments = uploaded.json()["attachments"].clone();
    assert_eq!(attachments[0]["mimetype"], "application/pdf");
    assert_eq!(attachments[0]["file_size"], 17);
    assert_eq!(attachments[0]["res_model"], "res.partner");
    assert_eq!(attachments[1]["mimetype"], "text/plain");
    let pdf = attachments[0]["id"].as_i64().unwrap();

    let path = format!("/api/v1/attachments/{pdf}/content");
    let served = server.get(&path, Some(&demo), None).await;
    assert_eq!(served.status, StatusCode::OK);
    assert_eq!(served.body, b"%PDF-1.7 contract");
    assert_eq!(served.header(header::CONTENT_TYPE), "application/pdf");
    assert!(
        served
            .header(header::CONTENT_DISPOSITION)
            .starts_with("inline; filename=\"contract.pdf\"")
    );
    assert_eq!(served.header(header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    let etag = served.header(header::ETAG).to_owned();
    assert_eq!(etag.len(), 66);
    let cached = server.get(&path, Some(&demo), Some(&etag)).await;
    assert_eq!(cached.status, StatusCode::NOT_MODIFIED);
    assert!(cached.body.is_empty());
    let download = server
        .get(&format!("{path}?download=true&unique=1"), Some(&demo), None)
        .await;
    assert!(
        download
            .header(header::CONTENT_DISPOSITION)
            .starts_with("attachment;")
    );
    assert!(download.header(header::CACHE_CONTROL).contains("immutable"));

    let too_large = vec![b'a'; TestServer::MAX_UPLOAD + 1];
    let refused = server
        .upload(
            "/api/v1/attachments",
            &demo,
            &[],
            &[("big.txt", &too_large)],
        )
        .await;
    assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE);

    let count = server
        .json(
            "/api/v1/models/ir.attachment/search_read",
            &demo,
            json!({ "domain": [["res_model", "=", "res.partner"], ["res_id", "=", partner]], "fields": ["name"] }),
        )
        .await;
    assert_eq!(count.json()["total"], 2);
}

#[tokio::test]
async fn attachments_follow_the_access_of_their_record() {
    let server = TestServer::start("api_attachment_access").await;
    let admin = server.login("admin", "admin-password").await;
    let demo = server.login("demo", "demo-password").await;
    let private = server
        .upload(
            "/api/v1/attachments",
            &admin,
            &[],
            &[("salaries.csv", b"a,b\n1,2\n")],
        )
        .await;
    let private_id = private.json()["attachments"][0]["id"].as_i64().unwrap();
    assert_eq!(private.json()["attachments"][0]["mimetype"], "text/csv");
    let path = format!("/api/v1/attachments/{private_id}/content");
    let missing = format!("/api/v1/attachments/{}/content", private_id + 1000);
    for (path, cookie, expected) in [
        (&path, Some(&demo), StatusCode::NOT_FOUND),
        (&missing, Some(&demo), StatusCode::NOT_FOUND),
        (&path, None, StatusCode::UNAUTHORIZED),
        (&missing, None, StatusCode::UNAUTHORIZED),
    ] {
        let answer = server.get(path, cookie.map(String::as_str), None).await;
        assert_eq!(
            answer.status, expected,
            "an attachment one cannot read looks like one that does not exist"
        );
    }
    let read = server
        .json(
            "/api/v1/models/ir.attachment/read",
            &demo,
            json!({ "ids": [private_id], "fields": ["name"] }),
        )
        .await;
    assert_eq!(read.status, StatusCode::FORBIDDEN);
    let listed = server
        .json(
            "/api/v1/models/ir.attachment/search_read",
            &demo,
            json!({ "domain": [], "fields": ["name"] }),
        )
        .await;
    assert_eq!(listed.json()["total"], 0);
    let found = server
        .json(
            "/api/v1/models/ir.attachment/name_search",
            &demo,
            json!({ "query": "salaries" }),
        )
        .await;
    assert_eq!(found.json()["results"], json!([]));

    let published = server
        .json(
            "/api/v1/models/ir.attachment/write",
            &admin,
            json!({ "ids": [private_id], "values": { "public": true } }),
        )
        .await;
    assert_eq!(published.status, StatusCode::OK);
    let anonymous = server.get(&path, None, None).await;
    assert_eq!(anonymous.status, StatusCode::OK);
    assert_eq!(anonymous.body, b"a,b\n1,2\n");

    let country = server
        .json(
            "/api/v1/models/res.country/search_read",
            &demo,
            json!({ "domain": [["code", "=", "PE"]], "fields": ["name"] }),
        )
        .await
        .json()["records"][0]["id"]
        .as_i64()
        .unwrap()
        .to_string();
    let on_country = server
        .upload(
            "/api/v1/attachments",
            &demo,
            &[("res_model", "res.country"), ("res_id", &country)],
            &[("flag.txt", b"flag")],
        )
        .await;
    assert_eq!(on_country.status, StatusCode::FORBIDDEN);

    let forged = server
        .json(
            "/api/v1/models/ir.attachment/create",
            &demo,
            json!({ "values": { "name": "x", "mimetype": "text/html" } }),
        )
        .await;
    assert_eq!(forged.status, StatusCode::FORBIDDEN);
    let link = server
        .create(
            &demo,
            "ir.attachment",
            json!({ "name": "Docs", "type": "url", "url": "https://example.com/docs" }),
        )
        .await;
    let redirect = server
        .get(
            &format!("/api/v1/attachments/{link}/content"),
            Some(&demo),
            None,
        )
        .await;
    assert_eq!(redirect.status, StatusCode::SEE_OTHER);
    assert_eq!(
        redirect.header(header::LOCATION),
        "https://example.com/docs"
    );
    let published = server
        .json(
            "/api/v1/models/ir.attachment/write",
            &demo,
            json!({ "ids": [link], "values": { "public": true } }),
        )
        .await;
    assert_eq!(
        published.status,
        StatusCode::FORBIDDEN,
        "only administrators publish attachments"
    );
    server
        .json(
            "/api/v1/models/ir.attachment/write",
            &admin,
            json!({ "ids": [link], "values": { "public": true } }),
        )
        .await;
    let anonymous = server
        .get(&format!("/api/v1/attachments/{link}/content"), None, None)
        .await;
    assert_eq!(
        anonymous.status,
        StatusCode::UNAUTHORIZED,
        "a public link never redirects strangers"
    );
}

#[tokio::test]
async fn images_are_uploaded_resized_and_served_by_size() {
    let server = TestServer::start("api_attachment_images").await;
    let admin = server.login("admin", "admin-password").await;
    let partner = server
        .create(&admin, "res.partner", json!({ "name": "Zoe" }))
        .await;

    let placeholder = server
        .get(
            &format!("/api/v1/image/res.partner/{partner}/image_1920/128"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(placeholder.status, StatusCode::OK);
    assert_eq!(placeholder.header(header::CONTENT_TYPE), "image/svg+xml");
    let svg = String::from_utf8(placeholder.body.clone()).unwrap();
    assert!(svg.contains(">Z</text>") && svg.contains("hsl("), "{svg}");
    let person = server
        .create(
            &admin,
            "res.partner",
            json!({ "name": "Luis", "parent_id": partner }),
        )
        .await;
    let person_svg = server
        .get(
            &format!("/api/v1/image/res.partner/{person}/image_1920/128"),
            Some(&admin),
            None,
        )
        .await;
    assert!(
        String::from_utf8(person_svg.body.clone())
            .unwrap()
            .contains(">L</text>"),
        "a person of a company shows the initial of their own name, not of `Zoe, Luis`"
    );

    let stored = server
        .upload(
            "/api/v1/content",
            &admin,
            &[],
            &[("logo.png", &png(600, 300))],
        )
        .await;
    assert_eq!(stored.status, StatusCode::OK, "{}", stored.json());
    assert_eq!(stored.json()["mimetype"], "image/png");
    let checksum = stored.json()["checksum"].as_str().unwrap().to_owned();
    let written = server
        .json(
            "/api/v1/models/res.partner/write",
            &admin,
            json!({ "ids": [partner], "values": { "image_1920": checksum } }),
        )
        .await;
    assert_eq!(written.status, StatusCode::OK, "{}", written.json());
    let history = server
        .json(
            "/api/v1/models/res.partner/history",
            &admin,
            json!({ "id": partner }),
        )
        .await;
    let change = history.json()["entries"][0]["changes"][0].clone();
    assert_eq!(
        (change["field"].as_str(), change["new"].as_str()),
        (Some("image_1920"), Some("File"))
    );

    for (size, width) in [
        (None, 600),
        (Some(1920), 600),
        (Some(256), 256),
        (Some(128), 128),
    ] {
        let path = match size {
            Some(size) => format!("/api/v1/image/res.partner/{partner}/image_1920/{size}"),
            None => format!("/api/v1/image/res.partner/{partner}/image_1920"),
        };
        let image = server.get(&path, Some(&admin), None).await;
        assert_eq!(image.status, StatusCode::OK);
        assert_eq!(image.header(header::CONTENT_TYPE), "image/png");
        let decoded = image::load_from_memory(&image.body).unwrap();
        assert_eq!(decoded.width(), width, "{path}");
    }
    let odd = server
        .get(
            &format!("/api/v1/image/res.partner/{partner}/image_1920/100"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(odd.status, StatusCode::BAD_REQUEST);

    let file = server
        .get(
            &format!(
                "/api/v1/content/res.partner/{partner}/image_1920?filename_field=name&download=true"
            ),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(file.status, StatusCode::OK);
    assert!(
        file.header(header::CONTENT_DISPOSITION)
            .starts_with("attachment; filename=\"Zoe\"")
    );

    let svg = server
        .upload(
            "/api/v1/content",
            &admin,
            &[],
            &[(
                "evil.svg",
                br#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>"#,
            )],
        )
        .await;
    let svg_checksum = svg.json()["checksum"].as_str().unwrap().to_owned();
    let refused = server
        .json(
            "/api/v1/models/res.partner/write",
            &admin,
            json!({ "ids": [partner], "values": { "image_1920": svg_checksum } }),
        )
        .await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        refused.json()["error"]["message"]
            .as_str()
            .unwrap()
            .contains("PNG")
    );

    let read = server
        .json(
            "/api/v1/models/res.partner/read",
            &admin,
            json!({ "ids": [partner], "fields": ["image_128"] }),
        )
        .await;
    assert_eq!(
        read.json()["records"][0]["image_128"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
}
