use std::time::Duration;

/// What an `AttemptLimiter` counts, each with its own limit in a sliding
/// window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttemptKind {
    /// Wrong passwords for one login.
    FailedLoginByLogin,
    /// Wrong passwords from one address, whatever the login.
    FailedLoginByAddress,
    /// Reset links asked for one login or email.
    PasswordResetByLogin,
    /// Reset links asked from one address.
    PasswordResetByAddress,
    /// Second factor codes given or sent again from one address.
    SecondFactorByAddress,
}

impl AttemptKind {
    pub const FIFTEEN_MINUTES: Duration = Duration::from_secs(15 * 60);
    pub const ONE_HOUR: Duration = Duration::from_secs(3600);

    pub fn limit(self) -> usize {
        match self {
            AttemptKind::FailedLoginByLogin => 10,
            AttemptKind::FailedLoginByAddress => 50,
            AttemptKind::PasswordResetByLogin => 3,
            AttemptKind::PasswordResetByAddress => 10,
            AttemptKind::SecondFactorByAddress => 30,
        }
    }

    pub fn window(self) -> Duration {
        match self {
            AttemptKind::FailedLoginByLogin
            | AttemptKind::FailedLoginByAddress
            | AttemptKind::SecondFactorByAddress => Self::FIFTEEN_MINUTES,
            AttemptKind::PasswordResetByLogin | AttemptKind::PasswordResetByAddress => {
                Self::ONE_HOUR
            }
        }
    }
}
