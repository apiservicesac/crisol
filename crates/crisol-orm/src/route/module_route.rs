use crisol_core::BoxFuture;

use super::{
    RouteAccess, RouteAttemptLimit, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crate::{Environment, OrmError};

/// An HTTP endpoint a module adds under `/api/v1` (Odoo's `@http.route`
/// in a module's controllers): `registry.route(..)`. The server matches
/// the method and the exact path among the installed modules' routes,
/// checks the access and the attempt limits, and runs the route in one
/// transaction as the superuser, in the language of the user it concerns
/// when there is one.
pub trait ModuleRoute: Send + Sync {
    fn method(&self) -> RouteMethod;

    /// The path under `/api/v1` (`/auth/signup`).
    fn path(&self) -> &'static str;

    /// One line for the API's OpenAPI document.
    fn summary(&self) -> &'static str;

    /// What it reads and answers, for the OpenAPI document: every route
    /// describes its request and answer.
    fn contract(&self) -> RouteContract;

    fn access(&self) -> RouteAccess {
        RouteAccess::Public
    }

    fn attempt_limits(&self) -> Vec<RouteAttemptLimit> {
        Vec::new()
    }

    /// Whether the server answers 204 at once and runs the route after
    /// answering, failures going to the log: what the route does must not
    /// show in the answer or its timing (whether an account exists).
    fn runs_after_answer(&self) -> bool {
        false
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>>;
}
