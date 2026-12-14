use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use crisol_orm::{Environment, Operation, OrmError};
use crisol_security::{
    ApiKeyAuthenticator, Grant, PermissionPolicy, SessionLoader, SessionObservers, UserContext,
    UserContextLoader,
};

use crate::http::{ActiveCompanies, RequestClient, RequestTiming, SessionCookie};
use crate::{ApiError, RequestHeaders, RequestStatistics, ServerState};

pub(crate) struct RequestScope {
    pub environment: Environment,
    pub user: Arc<UserContext>,
    pub policy: Arc<PermissionPolicy>,
    pub simulating: bool,
    pub developer_mode: bool,
    statistics: Arc<RequestStatistics>,
    timing: Option<Arc<RequestTiming>>,
}

impl RequestScope {
    pub(crate) const SIMULATE_HEADER: &'static str = "x-crisol-simulate-user";
    pub(crate) const DEVELOPER_MODE_HEADER: &'static str = "x-crisol-debug";
    pub(crate) const DEVELOPER_MODE_ON: &'static str = "1";
    pub(crate) const BEARER_PREFIX: &'static str = "Bearer ";

    pub(crate) async fn open(state: &ServerState, headers: &HeaderMap) -> Result<Self, ApiError> {
        let mut environment = state.begin_environment().await?;
        let mut policy = match Self::bearer_key(headers) {
            Some(key) => {
                let user = ApiKeyAuthenticator::resolve(&mut environment, key).await?;
                state.permissions.policy(&mut environment, &user).await?
            }
            None => {
                let token = SessionCookie::read(headers).ok_or_else(ApiError::not_authenticated)?;
                let subject = SessionLoader::load(&mut environment, &token).await?;
                SessionObservers::used(&mut environment, &token, &RequestClient::describe(headers))
                    .await?;
                state.permissions.policy_of(subject)
            }
        };
        let mut user = policy.subject().user.clone();
        let simulated = RequestHeaders::text(headers, Self::SIMULATE_HEADER)
            .and_then(|value| value.trim().parse::<i64>().ok())
            .filter(|simulated| *simulated != user.user_id);
        if let Some(simulated) = simulated {
            let mut checker = environment.with_access_policy(policy.clone());
            let allowed = checker
                .access_rule(Grant::NAME, &Operation::Read)
                .await?
                .is_some_and(|rule| rule.allowed);
            if !allowed {
                return Err(ApiError::from(OrmError::OperationDenied {
                    model: Grant::NAME.to_owned(),
                    operation: Operation::Read,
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
            policy = state.permissions.policy(&mut checker, &seen).await?;
            user = policy.subject().user.clone();
            environment = checker;
        }
        if let Some(narrowed) = ActiveCompanies::narrowed(headers, &user) {
            policy = state
                .permissions
                .policy(&mut environment, &narrowed)
                .await?;
            user = policy.subject().user.clone();
        }
        let environment = user.enter(environment, policy.clone());
        Ok(Self {
            environment,
            user,
            policy,
            simulating: simulated.is_some(),
            developer_mode: RequestHeaders::text(headers, Self::DEVELOPER_MODE_HEADER)
                .is_some_and(|value| value.trim() == Self::DEVELOPER_MODE_ON),
            statistics: state.statistics.clone(),
            timing: None,
        })
    }

    fn bearer_key(headers: &HeaderMap) -> Option<&str> {
        RequestHeaders::text(headers, header::AUTHORIZATION)
            .and_then(|value| value.strip_prefix(Self::BEARER_PREFIX))
            .map(str::trim)
            .filter(|key| !key.is_empty())
    }

    pub(crate) async fn may(
        &mut self,
        model: &str,
        operation: &Operation,
    ) -> Result<bool, ApiError> {
        if self.environment.registry().model(model).is_err() {
            return Ok(false);
        }
        Ok(self
            .environment
            .access_rule(model, operation)
            .await?
            .is_none_or(|rule| rule.allowed))
    }

    pub(crate) async fn ensure(
        &mut self,
        model: &str,
        operation: &Operation,
    ) -> Result<(), ApiError> {
        self.environment.registry().model(model)?;
        self.environment.check_operation(model, operation).await?;
        Ok(())
    }

    pub(crate) fn timed_by(&mut self, timing: Option<Arc<RequestTiming>>) {
        self.timing = timing;
    }

    pub(crate) async fn commit(self) -> Result<(), ApiError> {
        self.statistics.record(self.environment.query_count());
        if let Some(timing) = &self.timing {
            timing.record(self.environment.query_count());
        }
        if self.simulating {
            return Ok(self.environment.rollback().await?);
        }
        Ok(self.environment.commit().await?)
    }
}

impl FromRequestParts<ServerState> for RequestScope {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &ServerState,
    ) -> Result<Self, Self::Rejection> {
        let mut scope = Self::open(state, &parts.headers).await?;
        scope.timed_by(parts.extensions.get::<Arc<RequestTiming>>().cloned());
        Ok(scope)
    }
}
