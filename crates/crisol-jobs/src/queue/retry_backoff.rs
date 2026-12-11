use std::time::Duration;

/// How long a failed job waits before its next attempt: 30 seconds after
/// the first failure, then twice as long after each one, at most an hour.
pub struct RetryBackoff;

impl RetryBackoff {
    pub(crate) const FIRST_DELAY: Duration = Duration::from_secs(30);
    pub const LONGEST_DELAY: Duration = Duration::from_secs(60 * 60);

    /// The wait after the failed run number `attempt` (1 for the first).
    pub fn delay(attempt: i64) -> Duration {
        let doublings = u32::try_from(attempt.saturating_sub(1)).unwrap_or(u32::MAX);
        2u32.checked_pow(doublings)
            .and_then(|factor| Self::FIRST_DELAY.checked_mul(factor))
            .map_or(Self::LONGEST_DELAY, |delay| delay.min(Self::LONGEST_DELAY))
    }
}
