use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Extension, Query, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAttemptKey, RouteMethod, RouteRequest, RouteResponse, Routes,
};
use crisol_security::{AttemptKind, Authenticator};
use serde_json::Value as JsonValue;

use super::SessionEndpoints;
use crate::content::FileDownload;
use crate::http::{RequestClient, RequestCookies, RequestTiming, ResponseCookie, SessionCookie};
use crate::interface_groups::InterfaceGroups;
use crate::request_scope::RequestScope;
use crate::second_factor::SecondFactor;
use crate::{ApiError, ServerState};

pub(crate) struct ModuleRouteEndpoints;

impl ModuleRouteEndpoints {
    pub(crate) async fn dispatch(
        State(state): State<ServerState>,
        method: Method,
        uri: Uri,
        Query(query): Query<HashMap<String, String>>,
        headers: HeaderMap,
        timing: Option<Extension<Arc<RequestTiming>>>,
        body: Bytes,
    ) -> Result<Response, ApiError> {
        let route_method = match method {
            Method::GET => RouteMethod::Get,
            Method::POST => RouteMethod::Post,
            _ => return Err(Self::unknown()),
        };
        let registry = state.registry.current();
        let found = Routes::find(&registry, route_method, uri.path()).ok_or_else(Self::unknown)?;
        let route = found.route;
        let mut request = Self::request(query, &headers, &body)?;
        request.path_parameters = found.path_parameters;
        Self::count_attempts(&state, route.as_ref(), &request)?;
        if route.runs_after_answer() {
            tokio::spawn(async move {
                if let Err(error) = Self::run_after_answer(&state, route.as_ref(), &request).await {
                    tracing::warn!(message = %error.message, path = route.path(), "a route failed");
                }
            });
            return Ok(StatusCode::NO_CONTENT.into_response());
        }
        let timing = timing.map(|Extension(timing)| timing);
        Self::run(state, route.as_ref(), request, headers, timing).await
    }

    async fn run(
        state: ServerState,
        route: &dyn ModuleRoute,
        mut request: RouteRequest,
        headers: HeaderMap,
        timing: Option<Arc<RequestTiming>>,
    ) -> Result<Response, ApiError> {
        if route.access() == RouteAccess::User {
            return Self::run_as_user(state, route, request, headers, timing).await;
        }
        let mut environment = state.begin_environment().await?;
        let pending = match route.access() {
            RouteAccess::Public | RouteAccess::User => None,
            RouteAccess::PendingSession => {
                let token =
                    SessionCookie::read(&headers).ok_or_else(ApiError::not_authenticated)?;
                if let Some(address) = &request.client_address {
                    state
                        .attempts
                        .attempt(AttemptKind::SECOND_FACTOR_BY_ADDRESS, address)?;
                }
                let (session_id, user_id) =
                    Authenticator::pending(&mut environment, &token).await?;
                SecondFactor::speak_language_of(&mut environment, user_id).await?;
                request.user_id = Some(user_id);
                Some((token, session_id, user_id))
            }
        };
        let answer = environment
            .as_superuser(async |environment| route.handle(environment, &request).await)
            .await?;
        match answer {
            RouteResponse::NotFound(message) => {
                environment.rollback().await?;
                Err(ApiError::not_found(message))
            }
            RouteResponse::Refused(message) => {
                environment.commit().await?;
                Err(ApiError::validation(message))
            }
            RouteResponse::SignIn { user_id } => {
                SessionEndpoints::authenticated(state, environment, headers, user_id).await
            }
            RouteResponse::SessionCompleted { cookies } => {
                let (token, session_id, user_id) =
                    pending.ok_or_else(ApiError::not_authenticated)?;
                let user =
                    Authenticator::complete_pending(&mut environment, session_id, user_id).await?;
                let cookies = cookies
                    .iter()
                    .map(|cookie| ResponseCookie::header(cookie, state.secure_cookie))
                    .collect();
                SessionEndpoints::opened(state, environment, headers, token, user, cookies).await
            }
            answer => {
                let response = Self::respond(answer)?;
                environment.commit().await?;
                Ok(response)
            }
        }
    }

    fn respond(answer: RouteResponse) -> Result<Response, ApiError> {
        match answer {
            RouteResponse::Json(body) => Ok(Json(body).into_response()),
            RouteResponse::Accepted(body) => Ok((StatusCode::ACCEPTED, Json(body)).into_response()),
            RouteResponse::File(file) => FileDownload::response(file),
            RouteResponse::NoContent => Ok(StatusCode::NO_CONTENT.into_response()),
            RouteResponse::BadRequest(message) => Err(ApiError::bad_request(message)),
            RouteResponse::NotFound(message) => Err(ApiError::not_found(message)),
            RouteResponse::Refused(message) => Err(ApiError::validation(message)),
            RouteResponse::SignIn { .. } | RouteResponse::SessionCompleted { .. } => Err(
                ApiError::internal("only a route of the sign-in may open a session"),
            ),
        }
    }

    async fn run_as_user(
        state: ServerState,
        route: &dyn ModuleRoute,
        mut request: RouteRequest,
        headers: HeaderMap,
        timing: Option<Arc<RequestTiming>>,
    ) -> Result<Response, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.timed_by(timing);
        request.user_id = Some(scope.user.user_id);
        request.group_ids = InterfaceGroups::ids(&mut scope).await?;
        let response = Self::respond(route.handle(&mut scope.environment, &request).await?)?;
        scope.commit().await?;
        Ok(response)
    }

    async fn run_after_answer(
        state: &ServerState,
        route: &dyn ModuleRoute,
        request: &RouteRequest,
    ) -> Result<(), ApiError> {
        let mut environment = state.begin_environment().await?;
        environment
            .as_superuser(async |environment| route.handle(environment, request).await)
            .await?;
        environment.commit().await?;
        Ok(())
    }

    fn count_attempts(
        state: &ServerState,
        route: &dyn ModuleRoute,
        request: &RouteRequest,
    ) -> Result<(), ApiError> {
        for limit in route.attempt_limits() {
            let key = match limit.key {
                RouteAttemptKey::ClientAddress => request.client_address.clone(),
                RouteAttemptKey::BodyText(name) => Some(request.body_text(name).to_owned()),
            };
            if let Some(key) = key {
                let kind = AttemptKind::new(limit.name, limit.attempts, limit.window);
                state.attempts.attempt(kind, &key)?;
            }
        }
        Ok(())
    }

    fn request(
        query: HashMap<String, String>,
        headers: &HeaderMap,
        body: &Bytes,
    ) -> Result<RouteRequest, ApiError> {
        let body = match body.is_empty() {
            true => JsonValue::Null,
            false => serde_json::from_slice(body)
                .map_err(|error| ApiError::bad_request(format!("invalid JSON body: {error}")))?,
        };
        let client = RequestClient::describe(headers);
        Ok(RouteRequest {
            query,
            path_parameters: HashMap::new(),
            body,
            cookies: RequestCookies::of(headers),
            client_platform: client.platform().map(str::to_owned),
            client_browser: client.browser().map(str::to_owned),
            client_address: client.ip_address,
            user_id: None,
            group_ids: Vec::new(),
        })
    }

    fn unknown() -> ApiError {
        ApiError::not_found("unknown endpoint")
    }
}
