use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, header};
use crisol_core::FieldValues;
use crisol_hooks::BusChannel;
use crisol_loader::TranslationCatalog;
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_bus::services::BusNotifier;
use crisol_orm::{DiskAttachmentStore, Module, RegistryHandle};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::TestDatabase;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tower::ServiceExt;

async fn next_json(socket: &mut tokio_tungstenite::WebSocketStream<TcpStream>) -> Value {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), socket.next())
            .await
            .expect("an event in time")
            .unwrap()
            .unwrap();
        if let Message::Text(text) = message {
            return serde_json::from_str(text.as_str()).unwrap();
        }
    }
}

#[tokio::test]
async fn the_websocket_delivers_the_notifications_of_the_channels_a_user_may_read() {
    let modules: Vec<&dyn Module> = vec![&BaseModule, &BusModule];
    let database = TestDatabase::with_modules("api_bus_socket", &modules).await;
    let mut environment = database.environment().await;
    Authenticator::set_password(&mut environment, "admin", "admin-password")
        .await
        .unwrap();
    let customer = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Andina Textiles")],
        )
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();
    let state = ServerState {
        registry: RegistryHandle::new(database.registry.clone()),
        modules: Arc::new(vec![Arc::new(BaseModule), Arc::new(BusModule)]),
        pool: database.pool.clone(),
        translations: Arc::new(TranslationCatalog::from_modules(&modules).unwrap()),
        permissions: PermissionEngine::new(),
        secure_cookie: false,
        attachment_store: Arc::new(DiskAttachmentStore::new(
            std::env::temp_dir().join(format!("crisol_{}", database.name())),
        )),
        pdf_engine: None,
        max_upload_bytes: 1024 * 1024,
        attempts: Arc::new(AttemptLimiter::new()),
        trusted_proxies: Arc::new(Vec::new()),
        statistics: Arc::new(RequestStatistics::default()),
        field_labels: Arc::new(FieldLabelCache::default()),
    };
    let router = CrisolServer::router(state, None);
    let login = router
        .clone()
        .oneshot(
            Request::post("/api/v1/session/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "login": "admin", "password": "admin-password" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = login.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    let connect = async |origin: Option<&str>| {
        let mut request = format!("ws://{address}/api/v1/websocket")
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert(header::COOKIE, cookie.parse().unwrap());
        if let Some(origin) = origin {
            request
                .headers_mut()
                .insert(header::ORIGIN, origin.parse().unwrap());
        }
        let stream = TcpStream::connect(address).await.unwrap();
        tokio_tungstenite::client_async(request, stream).await
    };
    assert!(
        connect(Some("https://evil.example")).await.is_err(),
        "another site cannot open the socket"
    );

    let (mut socket, _) = connect(None).await.unwrap();
    let readable = BusChannel::record("res.partner", customer).to_string();
    let missing = BusChannel::record("res.partner", 999_999).to_string();
    socket
        .send(Message::Text(
            json!({ "event": "subscribe", "channels": [readable, missing], "last": 0 })
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
    let subscribed = next_json(&mut socket).await;
    assert_eq!(subscribed["type"], "bus/subscribed");
    let channels = subscribed["channels"].as_array().unwrap();
    assert!(channels.contains(&json!(readable)));
    assert!(
        !channels.contains(&json!(missing)),
        "a record that does not exist is not subscribed"
    );

    let mut environment = database.environment().await;
    BusNotifier::send(
        &mut environment,
        &BusChannel::record("res.partner", 999_999),
        "test/hidden",
        json!({}),
    )
    .await
    .unwrap();
    BusNotifier::send(
        &mut environment,
        &BusChannel::record("res.partner", customer),
        "mail.thread/updated",
        json!({ "part": "messages" }),
    )
    .await
    .unwrap();
    environment.commit().await.unwrap();
    let event = next_json(&mut socket).await;
    assert_eq!(event["type"], "mail.thread/updated", "{event}");
    assert_eq!(event["channel"], json!(readable));
    assert_eq!(event["payload"]["part"], "messages");
}
