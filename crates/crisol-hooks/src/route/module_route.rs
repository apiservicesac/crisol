use crisol_core::BoxFuture;

use super::{
    RouteAccess, RouteAttemptLimit, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_orm::{Environment, OrmError};

// Neither the answer nor its timing may reveal whether an account exists.
pub trait ModuleRoute: Send + Sync {
    fn method(&self) -> RouteMethod;

    fn path(&self) -> &'static str;

    fn summary(&self) -> &'static str;

    fn contract(&self) -> RouteContract;

    fn access(&self) -> RouteAccess {
        RouteAccess::Public
    }

    fn attempt_limits(&self) -> Vec<RouteAttemptLimit> {
        Vec::new()
    }

    fn runs_after_answer(&self) -> bool {
        false
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>>;
}
