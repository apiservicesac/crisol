use std::time::Duration;

pub struct RetryBackoff;

impl RetryBackoff {
    pub(crate) const FIRST_DELAY: Duration = Duration::from_secs(30);
    pub const LONGEST_DELAY: Duration = Duration::from_secs(60 * 60);

    pub fn delay(attempt: i64) -> Duration {
        let doublings = u32::try_from(attempt.saturating_sub(1)).unwrap_or(u32::MAX);
        2u32.checked_pow(doublings)
            .and_then(|factor| Self::FIRST_DELAY.checked_mul(factor))
            .map_or(Self::LONGEST_DELAY, |delay| delay.min(Self::LONGEST_DELAY))
    }
}
