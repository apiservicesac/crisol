use std::sync::OnceLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use tokio::sync::{OnceCell, Semaphore};

use crate::SecurityError;

/// Argon2id password hashes in PHC format (`$argon2id$v=19$...`). Each
/// hash costs 19 MiB and tens of milliseconds of CPU, so they run on the
/// blocking pool, a few at a time (`MAX_CONCURRENT_PER_CORE` per core):
/// a burst of logins waits instead of exhausting memory or stalling the
/// async workers.
pub(crate) struct PasswordDigest;

impl PasswordDigest {
    pub(crate) const MINIMUM_LENGTH: usize = 8;
    pub(crate) const MAX_CONCURRENT_PER_CORE: usize = 2;

    pub(crate) async fn hash(password: &str) -> Result<String, SecurityError> {
        if password.chars().count() < Self::MINIMUM_LENGTH {
            return Err(SecurityError::Hashing(format!(
                "the password needs at least {} characters",
                Self::MINIMUM_LENGTH
            )));
        }
        let password = password.to_owned();
        Self::run(move || {
            Argon2::default()
                .hash_password(password.as_bytes())
                .map(|hash| hash.to_string())
                .map_err(|error| SecurityError::Hashing(error.to_string()))
        })
        .await?
    }

    pub(crate) async fn verify(password: &str, stored_hash: &str) -> bool {
        let password = password.to_owned();
        let stored_hash = stored_hash.to_owned();
        Self::run(move || {
            PasswordHash::new(&stored_hash).is_ok_and(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
        })
        .await
        .unwrap_or(false)
    }

    /// Verifies the password against a hash of a random one, always
    /// false: an unknown login takes as long as a known one.
    pub(crate) async fn verify_decoy(password: &str) -> bool {
        static DECOY: OnceCell<String> = OnceCell::const_new();
        let decoy = DECOY
            .get_or_try_init(|| async {
                let random = crate::SessionToken::generate()?;
                Self::hash(random.value()).await
            })
            .await;
        match decoy {
            Ok(decoy) => Self::verify(password, decoy).await,
            Err(_) => false,
        }
    }

    /// Runs one hash on the blocking pool once a permit is free.
    async fn run<Output: Send + 'static>(
        work: impl FnOnce() -> Output + Send + 'static,
    ) -> Result<Output, SecurityError> {
        let _permit = Self::permits()
            .acquire()
            .await
            .map_err(|error| SecurityError::Hashing(error.to_string()))?;
        tokio::task::spawn_blocking(work)
            .await
            .map_err(|error| SecurityError::Hashing(error.to_string()))
    }

    fn permits() -> &'static Semaphore {
        static PERMITS: OnceLock<Semaphore> = OnceLock::new();
        PERMITS.get_or_init(|| {
            let cores = std::thread::available_parallelism().map_or(1, usize::from);
            Semaphore::new(cores * Self::MAX_CONCURRENT_PER_CORE)
        })
    }
}
