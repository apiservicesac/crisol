use std::future::Future;

/// Runs a future on a private thread with its own runtime and waits for it,
/// so code that cannot await (a `Drop`, a lazy initializer called inside a
/// test's runtime) can still talk to PostgreSQL.
pub(crate) struct BlockingRuntime;

impl BlockingRuntime {
    pub(crate) fn run<Work, Output>(work: Work) -> std::thread::Result<Output>
    where
        Work: Future<Output = Output> + Send + 'static,
        Output: Send + 'static,
    {
        std::thread::spawn(move || Self::runtime().block_on(work)).join()
    }

    /// A single-threaded runtime with I/O and timers, as sqlx needs.
    pub(crate) fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a test runtime starts")
    }
}
