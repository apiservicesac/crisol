use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::{AttemptKind, SecurityError};

/// The one limiter of the sign-in paths (login, second factor, the routes
/// of modules such as password resets): attempts per kind and key (a
/// login, an address) in a sliding
/// window, kept in the server's memory. Checking and recording happen
/// under one lock, so parallel requests cannot pass a limit together.
#[derive(Debug, Default)]
pub struct AttemptLimiter {
    attempts: Mutex<HashMap<(AttemptKind, String), VecDeque<Instant>>>,
}

impl AttemptLimiter {
    /// Keys kept at most; past it, expired keys are dropped first.
    pub(crate) const MAX_KEYS: usize = 100_000;

    pub fn new() -> Self {
        Self::default()
    }

    /// Fails when the key already has its kind's limit of attempts in the window.
    pub fn check(&self, kind: AttemptKind, key: &str) -> Result<(), SecurityError> {
        let now = Instant::now();
        let mut attempts = self.attempts.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(moments) = attempts.get_mut(&(kind, Self::normalized(key))) else {
            return Ok(());
        };
        Self::expire(moments, kind, now);
        match moments.front() {
            Some(oldest) if moments.len() >= kind.limit => Err(SecurityError::TooManyAttempts {
                retry_after: kind.window.saturating_sub(now.duration_since(*oldest)),
            }),
            _ => Ok(()),
        }
    }

    /// Checks, then counts one more attempt: requests that always count.
    pub fn attempt(&self, kind: AttemptKind, key: &str) -> Result<(), SecurityError> {
        self.check(kind, key)?;
        self.record(kind, key);
        Ok(())
    }

    /// Counts one attempt (a wrong password).
    pub fn record(&self, kind: AttemptKind, key: &str) {
        let now = Instant::now();
        let mut attempts = self.attempts.lock().unwrap_or_else(PoisonError::into_inner);
        if attempts.len() >= Self::MAX_KEYS {
            attempts.retain(|(kind, _), moments| {
                Self::expire(moments, *kind, now);
                !moments.is_empty()
            });
            if attempts.len() >= Self::MAX_KEYS {
                attempts.clear();
            }
        }
        let moments = attempts.entry((kind, Self::normalized(key))).or_default();
        Self::expire(moments, kind, now);
        moments.push_back(now);
    }

    /// Forgets the attempts of a key (the right password was given).
    pub fn clear(&self, kind: AttemptKind, key: &str) {
        self.attempts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&(kind, Self::normalized(key)));
    }

    fn expire(moments: &mut VecDeque<Instant>, kind: AttemptKind, now: Instant) {
        let window: Duration = kind.window;
        while moments
            .front()
            .is_some_and(|moment| now.duration_since(*moment) >= window)
        {
            moments.pop_front();
        }
    }

    fn normalized(key: &str) -> String {
        key.trim().to_lowercase()
    }
}
