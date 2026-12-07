use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use crisol_core::{BaseGroups, Domain, DomainOperator, Value};
use crisol_orm::{Environment, SearchOptions};
use crisol_security::{AttemptKind, Authenticator, DeviceTracker, SecurityError, UserContext};
use serde_json::{Value as JsonValue, json};

use crate::base_url_recorder::BaseUrlRecorder;
use crate::http::RequestClient;
use crate::http::SessionCookie;
use crate::request_scope::RequestScope;
use crate::requests::{LoginRequest, SecondFactorRequest};
use crate::responses::DisplayNames;
use crate::second_factor::SecondFactor;
use crate::{ApiError, ServerState};

/// Login, logout and the current session.
pub(crate) struct SessionEndpoints;

impl SessionEndpoints {
    pub(crate) const COMPANY_MODEL: &'static str = "res.company";
    pub(crate) const LANGUAGE_MODEL: &'static str = "res.lang";
    /// Odoo's formats of `en_US`, for a language without its own.
    pub(crate) const DEFAULT_DATE_FORMAT: &'static str = "%m/%d/%Y";
    pub(crate) const DEFAULT_TIME_FORMAT: &'static str = "%H:%M:%S";

    /// Checks the password; a user with a second factor (and no trusted
    /// browser) gets a pending session and `{"mfa": "<kind>"}` (with
    /// `error` when the code could not be sent), the others their session.
    pub(crate) async fn login(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<LoginRequest>,
    ) -> Result<Response, ApiError> {
        let mut environment = Self::environment(&state).await?;
        let user_id = Self::verify_limited(
            &state,
            &mut environment,
            &headers,
            request.login.trim(),
            &request.password,
        )
        .await?;
        Self::authenticated(state, environment, headers, user_id).await
    }

    /// Checks the password unless the login or the address had too many
    /// wrong ones lately (`AttemptLimiter`); a wrong one counts for both,
    /// the right one forgets the login's.
    async fn verify_limited(
        state: &ServerState,
        environment: &mut Environment,
        headers: &HeaderMap,
        login: &str,
        password: &str,
    ) -> Result<i64, ApiError> {
        let address = RequestClient::describe(headers).ip_address;
        state
            .attempts
            .check(AttemptKind::FailedLoginByLogin, login)?;
        if let Some(address) = &address {
            state
                .attempts
                .check(AttemptKind::FailedLoginByAddress, address)?;
        }
        match Authenticator::verify_credentials(environment, login, password).await {
            Ok(user_id) => {
                state.attempts.clear(AttemptKind::FailedLoginByLogin, login);
                Ok(user_id)
            }
            Err(error) => {
                if matches!(error, SecurityError::InvalidCredentials) {
                    state
                        .attempts
                        .record(AttemptKind::FailedLoginByLogin, login);
                    if let Some(address) = &address {
                        state
                            .attempts
                            .record(AttemptKind::FailedLoginByAddress, address);
                    }
                }
                Err(error.into())
            }
        }
    }

    /// Counts a second factor request of the address, failing past its limit.
    fn limit_second_factor(state: &ServerState, headers: &HeaderMap) -> Result<(), ApiError> {
        if let Some(address) = RequestClient::describe(headers).ip_address {
            state
                .attempts
                .attempt(AttemptKind::SecondFactorByAddress, &address)?;
        }
        Ok(())
    }

    /// The user proved their password (login, signup link): the second
    /// factor still due, with a pending session, or their session.
    pub(crate) async fn authenticated(
        state: ServerState,
        mut environment: Environment,
        headers: HeaderMap,
        user_id: i64,
    ) -> Result<Response, ApiError> {
        SecondFactor::speak_language_of(&mut environment, user_id).await?;
        if let Some(kind) = SecondFactor::required(&mut environment, user_id, &headers).await? {
            let token = Authenticator::open_pending_session(&mut environment, user_id).await?;
            let problem = SecondFactor::prepare(&mut environment, user_id, &headers).await?;
            environment.commit().await?;
            let mut body = json!({ "mfa": kind });
            if let Some(problem) = problem {
                body["error"] = JsonValue::String(problem);
            }
            let mut response = Json(body).into_response();
            response.headers_mut().insert(
                header::SET_COOKIE,
                SessionCookie::set(&token, state.secure_cookie),
            );
            return Ok(response);
        }
        let (token, user) = Authenticator::open_session(&mut environment, user_id).await?;
        Self::opened(state, environment, headers, token, user, None).await
    }

    /// `POST /session/mfa`: the second factor of a pending session. A wrong
    /// code is refused (and counted by the module) without ending it.
    pub(crate) async fn second_factor(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<SecondFactorRequest>,
    ) -> Result<Response, ApiError> {
        let token = SessionCookie::read(&headers).ok_or_else(ApiError::not_authenticated)?;
        Self::limit_second_factor(&state, &headers)?;
        let mut environment = Self::environment(&state).await?;
        let (session_id, user_id) = Authenticator::pending(&mut environment, &token).await?;
        SecondFactor::speak_language_of(&mut environment, user_id).await?;
        if let Some(reason) =
            SecondFactor::check(&mut environment, user_id, request.code.trim(), &headers).await?
        {
            environment.commit().await?;
            return Err(ApiError::validation(reason));
        }
        let trusted = if request.remember {
            SecondFactor::trust_device(&mut environment, user_id, &headers, state.secure_cookie)
                .await?
        } else {
            None
        };
        let user = Authenticator::complete_pending(&mut environment, session_id, user_id).await?;
        Self::opened(state, environment, headers, token, user, trusted).await
    }

    /// `POST /session/mfa/resend`: sends the second factor's email again.
    pub(crate) async fn resend_second_factor(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<StatusCode, ApiError> {
        let token = SessionCookie::read(&headers).ok_or_else(ApiError::not_authenticated)?;
        Self::limit_second_factor(&state, &headers)?;
        let mut environment = Self::environment(&state).await?;
        let (_, user_id) = Authenticator::pending(&mut environment, &token).await?;
        SecondFactor::speak_language_of(&mut environment, user_id).await?;
        let problem = SecondFactor::prepare(&mut environment, user_id, &headers).await?;
        environment.commit().await?;
        match problem {
            Some(problem) => Err(ApiError::validation(problem)),
            None => Ok(StatusCode::NO_CONTENT),
        }
    }

    async fn environment(state: &ServerState) -> Result<Environment, ApiError> {
        Ok(Environment::begin_with(
            state.registry.current(),
            &state.pool,
            &state.environment_services(),
        )
        .await?)
    }

    /// A session just opened: its device, the base URL an administrator
    /// reached, the session cookie (and the trusted browser's).
    async fn opened(
        state: ServerState,
        mut environment: Environment,
        headers: HeaderMap,
        token: crisol_security::SessionToken,
        user: UserContext,
        trusted_device: Option<axum::http::HeaderValue>,
    ) -> Result<Response, ApiError> {
        DeviceTracker::register(
            &mut environment,
            user.user_id,
            &token,
            &RequestClient::describe(&headers),
        )
        .await?;
        if user.has_group(BaseGroups::SYSTEM) {
            BaseUrlRecorder::record(&mut environment, &headers).await?;
        }
        let body = Self::describe(&mut environment, &user).await?;
        state.statistics.record(environment.query_count());
        environment.commit().await?;
        let mut response = Json(body).into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            SessionCookie::set(&token, state.secure_cookie),
        );
        if let Some(cookie) = trusted_device {
            response.headers_mut().append(header::SET_COOKIE, cookie);
        }
        Ok(response)
    }

    pub(crate) async fn logout(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        if let Some(token) = SessionCookie::read(&headers) {
            let mut environment = Environment::begin_with(
                state.registry.current(),
                &state.pool,
                &state.environment_services(),
            )
            .await?;
            Authenticator::logout(&mut environment, &token).await?;
            environment.commit().await?;
        }
        let mut response = StatusCode::NO_CONTENT.into_response();
        response
            .headers_mut()
            .insert(header::SET_COOKIE, SessionCookie::clear());
        Ok(response)
    }

    pub(crate) async fn current(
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
        let formats = Self::language_formats(environment, &user.language).await?;
        let company =
            |id: i64| json!({ "id": id, "name": names.get(&id).cloned().unwrap_or_default() });
        Ok(json!({
            "user": { "id": user.user_id, "name": user.name, "login": user.login, "lang": user.language },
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
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::LANGUAGE_MODEL,
                        &Domain::condition("code", DomainOperator::Equal, json!(lang)),
                        &["date_format", "time_format"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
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
