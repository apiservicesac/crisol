use std::hash::{BuildHasher, RandomState};
use std::sync::mpsc;
use std::time::SystemTime;

use sqlx::{Connection, PgConnection};

use crate::advisory_lock::AdvisoryLock;
use crate::blocking_runtime::BlockingRuntime;

/// Marks this test process as alive: an advisory lock named after a random
/// run token, held by a connection that lives as long as the process. The
/// databases of a run whose lock is free belong to a finished (or killed)
/// process and can be swept.
pub(crate) struct RunLease {
    token: String,
}

impl RunLease {
    /// Hex digits of the token, kept short to leave room in database names.
    pub(crate) const TOKEN_LENGTH: usize = 12;

    /// Takes the lock of a new run token and keeps it on a background thread
    /// until the process exits.
    pub(crate) fn acquire(admin_url: &str) -> Self {
        let token = Self::new_token();
        let (ready_sender, ready_receiver) = mpsc::channel();
        let admin_url = admin_url.to_owned();
        let lock_name = Self::lock_name(&token);
        std::thread::spawn(move || {
            BlockingRuntime::runtime().block_on(async move {
                let mut connection = PgConnection::connect(&admin_url)
                    .await
                    .expect("connect to the dev database");
                AdvisoryLock::acquire(&mut connection, &lock_name).await;
                ready_sender.send(()).expect("the run waits for its lease");
                std::future::pending::<()>().await;
            });
        });
        ready_receiver.recv().expect("the run lease is taken");
        Self { token }
    }

    pub(crate) fn token(&self) -> &str {
        &self.token
    }

    /// The advisory lock held while the run with this token is alive.
    pub(crate) fn lock_name(token: &str) -> String {
        format!("crisol test run {token}")
    }

    fn new_token() -> String {
        let seed = RandomState::new().hash_one((std::process::id(), SystemTime::now()));
        let digits = format!("{seed:016x}");
        digits[..Self::TOKEN_LENGTH].to_owned()
    }
}
