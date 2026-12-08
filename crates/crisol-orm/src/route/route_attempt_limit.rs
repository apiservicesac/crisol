use std::time::Duration;

use super::RouteAttemptKey;

/// At most `attempts` calls of a route per key in a sliding `window`,
/// counted by the server before the route runs (a password reset asks for
/// a few links an hour per login and per address).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteAttemptLimit {
    /// Unique among the limits of every route (`auth_signup.reset_by_login`).
    pub name: &'static str,
    pub key: RouteAttemptKey,
    pub attempts: usize,
    pub window: Duration,
}
