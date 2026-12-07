use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::{Environment, SearchOptions};
use crisol_security::{Authenticator, DeviceTracker, UserContext};
use serde_json::{Value as JsonValue, json};

use crate::base_url_recorder::BaseUrlRecorder;
use crate::request_client::RequestClient;
use crate::request_scope::RequestScope;
use crate::requests::LoginRequest;
use crate::serialization::DisplayNames;
use crate::session_cookie::SessionCookie;
use crate::{ApiError, ServerState};

/// Login, logout and the current session.
pub struct SessionEndpoints;

impl SessionEndpoints {
    pub const COMPANY_MODEL: &'static str = "res.company";
    pub const LANGUAGE_MODEL: &'static str = "res.lang";
    /// Odoo's formats of `en_US`, for a language without its own.
    pub const DEFAULT_DATE_FORMAT: &'static str = "%m/%d/%Y";
    pub const DEFAULT_TIME_FORMAT: &'static str = "%H:%M:%S";

    pub async fn login(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<LoginRequest>,
    ) -> Result<Response, ApiError> {
        let mut environment = Environment::begin(state.registry.current(), &state.pool).await?;
        let (token, user) =
            Authenticator::login(&mut environment, request.login.trim(), &request.password).await?;
        DeviceTracker::register(
            &mut environment,
            user.user_id,
            &token,
            &RequestClient::describe(&headers),
        )
        .await?;
        if user.has_group(BaseUrlRecorder::SYSTEM_GROUP) {
            BaseUrlRecorder::record(&mut environment, &headers).await?;
        }
        let body = Self::describe(&mut environment, &user).await?;
        environment.commit().await?;
        let mut response = Json(body).into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            SessionCookie::set(&token, state.secure_cookie),
        );
        Ok(response)
    }

    pub async fn logout(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        if let Some(token) = SessionCookie::read(&headers) {
            let mut environment = Environment::begin(state.registry.current(), &state.pool).await?;
            Authenticator::logout(&mut environment, &token).await?;
            environment.commit().await?;
        }
        let mut response = StatusCode::NO_CONTENT.into_response();
        response
            .headers_mut()
            .insert(header::SET_COOKIE, SessionCookie::clear());
        Ok(response)
    }

    pub async fn current(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let body = Self::describe(&mut scope.environment, &scope.user).await?;
        scope.commit().await?;
        Ok(Json(body))
    }

    async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<JsonValue, ApiError> {
        let names =
            DisplayNames::resolve(environment, Self::COMPANY_MODEL, &user.company_ids).await?;
        let formats = Self::language_formats(environment, &user.lang).await?;
        let company =
            |id: i64| json!({ "id": id, "name": names.get(&id).cloned().unwrap_or_default() });
        Ok(json!({
            "user": { "id": user.user_id, "name": user.name, "login": user.login, "lang": user.lang },
            "company": company(user.company_id),
            "companies": user.company_ids.iter().map(|id| company(*id)).collect::<Vec<_>>(),
            "groups": user.group_xml_ids,
            "lang_parameters": formats,
        }))
    }

    /// The date and time formats of the user's language (Odoo's `lang_parameters`), strftime patterns.
    async fn language_formats(
        environment: &mut Environment,
        lang: &str,
    ) -> Result<JsonValue, ApiError> {
        environment.enter_sudo();
        let rows = environment
            .search_read(
                Self::LANGUAGE_MODEL,
                &Domain::condition("code", DomainOperator::Equal, json!(lang)),
                &["date_format", "time_format"],
                &SearchOptions::new().limit(1),
            )
            .await;
        environment.leave_sudo();
        let row = rows?.into_iter().next().unwrap_or_default();
        let format = |field_name: &str, fallback: &str| {
            row.get(field_name)
                .and_then(Value::as_text)
                .unwrap_or(fallback)
                .to_owned()
        };
        Ok(json!({
            "date_format": format("date_format", Self::DEFAULT_DATE_FORMAT),
            "time_format": format("time_format", Self::DEFAULT_TIME_FORMAT),
        }))
    }
}
