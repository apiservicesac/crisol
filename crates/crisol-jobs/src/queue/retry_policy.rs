use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    attempts: i64,
    first_delay: Duration,
    longest_delay: Duration,
}

impl RetryPolicy {
    pub const JOBS: Self = Self::new(5, Duration::from_secs(30), Duration::from_secs(60 * 60));

    pub const fn new(attempts: i64, first_delay: Duration, longest_delay: Duration) -> Self {
        Self {
            attempts,
            first_delay,
            longest_delay,
        }
    }

    pub const fn attempts(&self) -> i64 {
        self.attempts
    }

    pub fn longest_delay(&self) -> Duration {
        self.longest_delay
    }

    pub fn delay(&self, attempt: i64) -> Duration {
        let doublings = u32::try_from(attempt.saturating_sub(1)).unwrap_or(u32::MAX);
        2u32.checked_pow(doublings)
            .and_then(|factor| self.first_delay.checked_mul(factor))
            .map_or(self.longest_delay, |delay| delay.min(self.longest_delay))
    }

    pub fn retry_after(&self, failed_attempts: i64) -> Option<Duration> {
        (failed_attempts < self.attempts).then(|| self.delay(failed_attempts))
    }
}
