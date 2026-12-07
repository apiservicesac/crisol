use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post};
use tower_http::services::{ServeDir, ServeFile};

use crate::endpoints::{
    ActionEndpoints, AttachmentEndpoints, ContentEndpoints, GroupEndpoints, HistoryEndpoints,
    ImageEndpoints, MenuEndpoints, MetadataEndpoints, OpenApiEndpoints, PermissionEndpoints,
    RecordEndpoints, ReportEndpoints, SessionEndpoints, SignupEndpoints,
};
use crate::{ApiError, CrossSiteGuard, ForwardedHeaders, SecurityHeaders, ServerState};

/// Builds the router and serves it.
pub struct CrisolServer;

impl CrisolServer {
    /// Room for the multipart framing around the largest accepted file.
    pub const MULTIPART_OVERHEAD: usize = 64 * 1024;

    pub fn router(state: ServerState, web_directory: Option<&Path>) -> Router {
        let upload_limit = state.max_upload_bytes + Self::MULTIPART_OVERHEAD;
        let api = Router::new()
            .route("/session/login", post(SessionEndpoints::login))
            .route("/session/mfa", post(SessionEndpoints::second_factor))
            .route(
                "/session/mfa/resend",
                post(SessionEndpoints::resend_second_factor),
            )
            .route("/session/logout", post(SessionEndpoints::logout))
            .route("/session", get(SessionEndpoints::current))
            .route(
                "/auth/signup",
                get(SignupEndpoints::info).post(SignupEndpoints::signup),
            )
            .route(
                "/auth/reset_password",
                post(SignupEndpoints::reset_password),
            )
            .route("/menus", get(MenuEndpoints::list))
            .route("/actions", get(ActionEndpoints::list))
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
            .route("/models/{model}/onchange", post(RecordEndpoints::onchange))
            .route(
                "/models/{model}/name_search",
                post(RecordEndpoints::name_search),
            )
            .route(
                "/models/{model}/read_group",
                post(GroupEndpoints::read_group),
            )
            .route("/models/{model}/history", post(HistoryEndpoints::history))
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
            .route(
                "/permissions/privileges",
                get(PermissionEndpoints::privileges),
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
            .route("/reports", get(ReportEndpoints::list))
            .route("/report/{converter}/{report}", get(ReportEndpoints::print))
            .route("/report/jobs/{id}", get(ReportEndpoints::job))
            .route(
                "/report/jobs/{id}/content",
                get(ReportEndpoints::job_content),
            )
            .route("/image/{model}/{id}/{field}", get(ImageEndpoints::original))
            .route(
                "/image/{model}/{id}/{field}/{size}",
                get(ImageEndpoints::sized),
            )
            .fallback(|| async { ApiError::not_found("unknown endpoint") });
        let secure = state.secure_cookie;
        let api = api.layer(middleware::from_fn(CrossSiteGuard::check)).layer(
            middleware::from_fn_with_state(state.clone(), ForwardedHeaders::normalize),
        );
        let router = Router::new()
            .nest("/api/v1", api)
            .route("/api/openapi.json", get(OpenApiEndpoints::document))
            .with_state(state);
        let router = match web_directory {
            Some(directory) => {
                let index = ServeFile::new(directory.join("index.html"));
                router.fallback_service(ServeDir::new(directory).fallback(index))
            }
            None => router,
        };
        SecurityHeaders::apply(router, secure)
    }

    /// Serves until `shutdown` completes, then finishes the requests in
    /// flight.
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
