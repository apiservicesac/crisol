use std::time::Duration;

/// What an `AttemptLimiter` counts, with its limit in a sliding window:
/// the server's sign-in limits below, and the limits module routes declare
/// (`RouteAttemptLimit`), told apart by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttemptKind {
    pub name: &'static str,
    pub limit: usize,
    pub window: Duration,
}

impl AttemptKind {
    pub const FIFTEEN_MINUTES: Duration = Duration::from_secs(15 * 60);
    /// Wrong passwords for one login.
    pub const FAILED_LOGIN_BY_LOGIN: Self =
        Self::new("failed_login_by_login", 10, Self::FIFTEEN_MINUTES);
    /// Wrong passwords from one address, whatever the login.
    pub const FAILED_LOGIN_BY_ADDRESS: Self =
        Self::new("failed_login_by_address", 50, Self::FIFTEEN_MINUTES);
    /// Second factor codes given or sent again from one address.
    pub const SECOND_FACTOR_BY_ADDRESS: Self =
        Self::new("second_factor_by_address", 30, Self::FIFTEEN_MINUTES);

    pub const fn new(name: &'static str, limit: usize, window: Duration) -> Self {
        Self {
            name,
            limit,
            window,
        }
    }
}
