use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use crisol_orm::{Environment, MethodExposure, Registry};
use crisol_security::{AttemptKind, Authenticator};
use serde_json::{Value as JsonValue, json};

use super::SessionEndpoints;
use crate::request_client::RequestClient;
use crate::requests::{ResetPasswordRequest, SignupQuery, SignupRequest};
use crate::{ApiError, ServerState};

/// The pages of signup links, without a session (Odoo's `/web/signup` and
/// `/web/reset_password`): they call the private methods `auth_signup`
/// declares on `res.users` as the superuser, and answer 404 without it.
pub(crate) struct SignupEndpoints;

impl SignupEndpoints {
    pub(crate) const USER_MODEL: &'static str = "res.users";
    pub(crate) const INFO_METHOD: &'static str = "signup_retrieve_info";
    pub(crate) const SIGNUP_METHOD: &'static str = "signup";
    pub(crate) const RESET_METHOD: &'static str = "reset_password";

    /// `GET /auth/signup?token=` → `{ "name", "login" }`, or 404 for a link
    /// that is not valid any more.
    pub(crate) async fn info(
        State(state): State<ServerState>,
        Query(query): Query<SignupQuery>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut environment = Self::environment(&state).await?;
        let info = Self::call(
            &mut environment,
            Self::INFO_METHOD,
            json!({"token": query.token}),
        )
        .await?;
        environment.rollback().await?;
        if !info.is_object() {
            return Err(ApiError::not_found(
                "The link is not valid or expired".to_owned(),
            ));
        }
        Ok(Json(info))
    }

    /// `POST /auth/signup` `{ "token", "password" }`: sets the password,
    /// spends the link and answers like a login: the session, or the
    /// second factor still due (a link never skips it).
    pub(crate) async fn signup(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<SignupRequest>,
    ) -> Result<Response, ApiError> {
        let mut environment = Self::environment(&state).await?;
        let login = Self::call(
            &mut environment,
            Self::SIGNUP_METHOD,
            json!({"token": request.token, "password": request.password}),
        )
        .await?;
        let login = login.as_str().unwrap_or_default().to_owned();
        let user_id =
            Authenticator::verify_credentials(&mut environment, &login, &request.password).await?;
        SessionEndpoints::authenticated(state, environment, headers, user_id).await
    }

    /// `POST /auth/reset_password` `{ "login" }`: emails a reset link to the
    /// user of that login or email; answers 204 whether one exists or not.
    /// A login and an address only ask for a few links an hour. The link is
    /// sent after answering, so the answer's time tells nobody whether the
    /// account exists either; failures go to the server log.
    pub(crate) async fn reset_password(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<ResetPasswordRequest>,
    ) -> Result<StatusCode, ApiError> {
        if let Some(address) = RequestClient::describe(&headers).ip_address {
            state
                .attempts
                .attempt(AttemptKind::PasswordResetByAddress, &address)?;
        }
        state
            .attempts
            .attempt(AttemptKind::PasswordResetByLogin, &request.login)?;
        Self::installed(&state.registry.current(), Self::RESET_METHOD)?;
        tokio::spawn(async move {
            if let Err(error) = Self::send_reset_link(&state, request.login).await {
                tracing::warn!(message = %error.message, "a password reset failed");
            }
        });
        Ok(StatusCode::NO_CONTENT)
    }

    async fn send_reset_link(state: &ServerState, login: String) -> Result<(), ApiError> {
        let mut environment = Self::environment(state).await?;
        Self::call(
            &mut environment,
            Self::RESET_METHOD,
            json!({"login": login}),
        )
        .await?;
        environment.commit().await?;
        Ok(())
    }

    async fn environment(state: &ServerState) -> Result<Environment, ApiError> {
        Ok(Environment::begin(state.registry.current(), &state.pool)
            .await?
            .with_attachment_store(state.attachment_store.clone())
            .with_translator(state.translations.clone()))
    }

    /// Fails with 404 unless `auth_signup` declares the private method.
    fn installed(registry: &Registry, method: &str) -> Result<(), ApiError> {
        let not_installed = || ApiError::not_found("Signup is not installed".to_owned());
        let chain = registry
            .method(Self::USER_MODEL, method)
            .map_err(|_| not_installed())?;
        if chain.exposure != MethodExposure::Private {
            return Err(not_installed());
        }
        Ok(())
    }

    /// A private method of `res.users`, as the superuser.
    async fn call(
        environment: &mut Environment,
        method: &str,
        arguments: JsonValue,
    ) -> Result<JsonValue, ApiError> {
        Self::installed(environment.registry(), method)?;
        Ok(environment
            .browse(Self::USER_MODEL, Vec::new())
            .call(environment, method, arguments)
            .await?)
    }
}
