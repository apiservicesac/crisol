use std::time::Duration;

use super::RouteAttemptKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteAttemptLimit {
    pub name: &'static str,
    pub key: RouteAttemptKey,
    pub attempts: usize,
    pub window: Duration,
}
