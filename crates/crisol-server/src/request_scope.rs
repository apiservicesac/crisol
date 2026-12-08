use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use crisol_orm::{Environment, Operation, OrmError};
use crisol_security::{
    ApiKeyAuthenticator, DeviceTracker, PermissionPolicy, SessionLoader, UserContext,
    UserContextLoader,
};

use crate::http::RequestClient;
use crate::http::SessionCookie;
use crate::{ApiError, RequestStatistics, ServerState};

/// One authenticated request: the logged-in user and an environment with
/// their user id, companies, language, timezone and permission policy,
/// inside one transaction. The ORM enforces the policy on every operation.
///
/// A user who may read permissions can send `X-Crisol-Simulate-User` to see
/// the application as another user whose groups they all have: the
/// request runs with that user's policy, its transaction is always rolled
/// back, and methods that change data (and may reach outside, such as
/// sending mail) are refused.
///
/// `X-Crisol-Debug: 1` marks a request of the web client in developer mode,
/// where Technical Features count among the user's groups
/// (`InterfaceGroups`).
pub(crate) struct RequestScope {
    pub environment: Environment,
    pub user: UserContext,
    pub policy: Arc<PermissionPolicy>,
    pub simulating: bool,
    pub developer_mode: bool,
    statistics: Arc<RequestStatistics>,
}

impl RequestScope {
    pub(crate) const SIMULATE_HEADER: &'static str = "x-crisol-simulate-user";
    pub(crate) const SIMULATION_MODEL: &'static str = "crisol.grant";
    pub(crate) const DEVELOPER_MODE_HEADER: &'static str = "x-crisol-debug";
    pub(crate) const DEVELOPER_MODE_ON: &'static str = "1";
    pub(crate) const BEARER_PREFIX: &'static str = "Bearer ";

    pub(crate) async fn open(state: &ServerState, headers: &HeaderMap) -> Result<Self, ApiError> {
        let mut environment = Environment::begin_with(
            state.registry.current(),
            &state.pool,
            &state.environment_services(),
        )
        .await?;
        let (mut user, mut policy) = match Self::bearer_key(headers) {
            Some(key) => {
                let user = ApiKeyAuthenticator::resolve(&mut environment, key).await?;
                let policy = state.permissions.policy(&mut environment, &user).await?;
                (user, policy)
            }
            None => {
                let token = SessionCookie::read(headers).ok_or_else(ApiError::not_authenticated)?;
                let session = SessionLoader::load(&mut environment, &token).await?;
                DeviceTracker::touch(&mut environment, &token, &RequestClient::describe(headers))
                    .await?;
                (session.user, state.permissions.policy_of(session.subject))
            }
        };
        let simulated = headers
            .get(Self::SIMULATE_HEADER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<i64>().ok())
            .filter(|simulated| *simulated != user.user_id);
        if let Some(simulated) = simulated {
            let mut checker = environment.with_access_policy(policy.clone());
            let allowed = checker
                .access_rule(Self::SIMULATION_MODEL, Operation::READ)
                .await?
                .is_some_and(|rule| rule.allowed);
            if !allowed {
                return Err(ApiError::from(OrmError::OperationDenied {
                    model: Self::SIMULATION_MODEL.to_owned(),
                    operation: Operation::READ.to_owned(),
                }));
            }
            checker.set_access_policy(None);
            let seen = UserContextLoader::load(&mut checker, simulated).await?;
            if !seen
                .group_ids
                .iter()
                .all(|group_id| user.group_ids.contains(group_id))
            {
                return Err(ApiError::new(
                    StatusCode::FORBIDDEN,
                    ApiError::ACCESS_DENIED,
                    "You cannot see the application as a user with groups you do not have",
                ));
            }
            user = seen;
            policy = state.permissions.policy(&mut checker, &user).await?;
            environment = checker;
        }
        if let Some(timezone) = &user.timezone {
            environment = environment.with_context(|context| context.with_timezone(timezone));
        }
        if let Some(session_id) = user.session_id {
            environment = environment.with_context(|context| context.with_session(session_id));
        }
        let environment = environment
            .with_context(|context| {
                context
                    .with_user(user.user_id)
                    .with_companies(user.company_ids.clone())
                    .with_company(user.company_id)
                    .with_language(&user.language)
            })
            .with_access_policy(policy.clone());
        Ok(Self {
            environment,
            user,
            policy,
            simulating: simulated.is_some(),
            developer_mode: headers
                .get(Self::DEVELOPER_MODE_HEADER)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.trim() == Self::DEVELOPER_MODE_ON),
            statistics: state.statistics.clone(),
        })
    }

    /// The API key of `Authorization: Bearer <key>`, which programs send
    /// instead of the session cookie.
    fn bearer_key(headers: &HeaderMap) -> Option<&str> {
        headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix(Self::BEARER_PREFIX))
            .map(str::trim)
            .filter(|key| !key.is_empty())
    }

    /// Whether the user may do an operation on a model at all.
    pub(crate) async fn may(&mut self, model: &str, operation: &str) -> Result<bool, ApiError> {
        if self.environment.registry().model(model).is_err() {
            return Ok(false);
        }
        Ok(self
            .environment
            .access_rule(model, operation)
            .await?
            .is_none_or(|rule| rule.allowed))
    }

    /// Fails unless the user may do the operation on the model at all.
    pub(crate) async fn ensure(&mut self, model: &str, operation: &str) -> Result<(), ApiError> {
        self.environment.registry().model(model)?;
        self.environment.check_operation(model, operation).await?;
        Ok(())
    }

    /// Commits the request, or rolls it back when simulating another user.
    pub(crate) async fn commit(self) -> Result<(), ApiError> {
        self.statistics.record(self.environment.query_count());
        if self.simulating {
            return Ok(self.environment.rollback().await?);
        }
        Ok(self.environment.commit().await?)
    }
}

impl FromRequestParts<ServerState> for RequestScope {
    type Rejection = ApiError;

    /// The scope of an authenticated request, as a handler argument.
    async fn from_request_parts(
        parts: &mut Parts,
        state: &ServerState,
    ) -> Result<Self, Self::Rejection> {
        Self::open(state, &parts.headers).await
    }
}
