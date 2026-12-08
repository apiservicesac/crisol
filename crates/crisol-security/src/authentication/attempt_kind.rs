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
            Self::FailedLoginByLogin => 10,
            Self::FailedLoginByAddress => 50,
            Self::PasswordResetByLogin => 3,
            Self::PasswordResetByAddress => 10,
            Self::SecondFactorByAddress => 30,
        }
    }

    pub fn window(self) -> Duration {
        match self {
            Self::FailedLoginByLogin | Self::FailedLoginByAddress | Self::SecondFactorByAddress => {
                Self::FIFTEEN_MINUTES
            }
            Self::PasswordResetByLogin | Self::PasswordResetByAddress => Self::ONE_HOUR,
        }
    }
}
