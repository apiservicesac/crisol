use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::{AttemptKind, SecurityError};

#[derive(Debug, Default)]
pub struct AttemptLimiter {
    // One lock for check and count, so parallel requests cannot pass a limit together.
    attempts: Mutex<HashMap<(AttemptKind, String), VecDeque<Instant>>>,
}

impl AttemptLimiter {
    pub(crate) const MAX_KEYS: usize = 100_000;

    pub fn new() -> Self {
        Self::default()
    }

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

    pub fn attempt(&self, kind: AttemptKind, key: &str) -> Result<(), SecurityError> {
        self.check(kind, key)?;
        self.record(kind, key);
        Ok(())
    }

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
