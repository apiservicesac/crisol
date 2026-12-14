use std::net::SocketAddr;
use std::path::Path;

use axum::Extension;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post};
use tower_http::compression::CompressionLayer;

use crate::bus::BusHub;
use crate::endpoints::{
    AttachmentEndpoints, BusEndpoints, ContentEndpoints, GroupEndpoints, ImageEndpoints,
    MetadataEndpoints, ModuleRouteEndpoints, OpenApiEndpoints, PermissionEndpoints,
    RecordEndpoints, SessionEndpoints,
};
use crate::http::RequestTiming;
use crate::{CrossSiteGuard, ForwardedHeaders, SecurityHeaders, ServerState, WebClient};

pub struct CrisolServer;

impl CrisolServer {
    pub(crate) const MULTIPART_OVERHEAD: usize = 64 * 1024;

    pub fn router(state: ServerState, web_directory: Option<&Path>) -> Router {
        let upload_limit = state.max_upload_bytes + Self::MULTIPART_OVERHEAD;
        let hub = BusHub::new(state.clone());
        let api = Router::new()
            .route("/websocket", get(BusEndpoints::websocket))
            .route("/session/login", post(SessionEndpoints::login))
            .route("/session/logout", post(SessionEndpoints::logout))
            .route("/session", get(SessionEndpoints::current))
            .route("/models/{model}/fields", get(MetadataEndpoints::fields))
            .route(
                "/models/{model}/views/{view_type}",
                get(MetadataEndpoints::view),
            )
            .route(
                "/models/{model}/search_read",
                post(RecordEndpoints::search_read),
            )
            .route("/models/{model}/read", post(RecordEndpoints::read))
            .route("/models/{model}/create", post(RecordEndpoints::create))
            .route("/models/{model}/write", post(RecordEndpoints::write))
            .route("/models/{model}/unlink", post(RecordEndpoints::unlink))
            .route("/models/{model}/copy", post(RecordEndpoints::copy))
            .route("/models/{model}/onchange", post(RecordEndpoints::onchange))
            .route(
                "/models/{model}/name_search",
                post(RecordEndpoints::name_search),
            )
            .route(
                "/models/{model}/read_group",
                post(GroupEndpoints::read_group),
            )
            .route(
                "/models/{model}/read_group_combinations",
                post(GroupEndpoints::read_group_combinations),
            )
            .route("/models/{model}/export", post(RecordEndpoints::export))
            .route("/models/{model}/import", post(RecordEndpoints::import))
            .route(
                "/permissions/operations/{model}",
                get(PermissionEndpoints::operations),
            )
            .route("/permissions/explain", post(PermissionEndpoints::explain))
            .route("/permissions/simulate", post(PermissionEndpoints::simulate))
            .route(
                "/permissions/grants/{id}/review",
                get(PermissionEndpoints::review),
            )
            .route("/models/{model}/call/{method}", post(RecordEndpoints::call))
            .route(
                "/attachments",
                post(AttachmentEndpoints::upload).layer(DefaultBodyLimit::max(upload_limit)),
            )
            .route(
                "/attachments/{id}/content",
                get(AttachmentEndpoints::content),
            )
            .route(
                "/content",
                post(ContentEndpoints::upload).layer(DefaultBodyLimit::max(upload_limit)),
            )
            .route(
                "/content/{model}/{id}/{field}",
                get(ContentEndpoints::download),
            )
            .route("/image/{model}/{id}/{field}", get(ImageEndpoints::original))
            .route(
                "/image/{model}/{id}/{field}/{size}",
                get(ImageEndpoints::sized),
            )
            .fallback(ModuleRouteEndpoints::dispatch);
        let secure = state.secure_cookie;
        let api = api
            .layer(middleware::from_fn(CrossSiteGuard::check))
            .layer(middleware::from_fn_with_state(
                state.clone(),
                ForwardedHeaders::normalize,
            ))
            .layer(middleware::from_fn(RequestTiming::measure))
            .layer(Extension(hub));
        let router = Router::new()
            .nest("/api/v1", api)
            .route("/api/openapi.json", get(OpenApiEndpoints::document))
            .with_state(state);
        let router = match web_directory {
            Some(directory) => router.merge(WebClient::router(directory)),
            None => router,
        };
        SecurityHeaders::apply(router.layer(CompressionLayer::new()), secure)
    }

    pub async fn serve<Shutdown>(
        router: Router,
        address: SocketAddr,
        shutdown: Shutdown,
    ) -> std::io::Result<()>
    where
        Shutdown: Future<Output = ()> + Send + 'static,
    {
        let listener = tokio::net::TcpListener::bind(address).await?;
        tracing::info!(%address, "crisol is listening");
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown)
        .await
    }
}
