use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct RequestStatistics {
    statements: AtomicU64,
}

impl RequestStatistics {
    pub fn record(&self, statements: u64) {
        self.statements.fetch_add(statements, Ordering::Relaxed);
        tracing::debug!(statements, "request finished");
    }

    pub fn statements(&self) -> u64 {
        self.statements.load(Ordering::Relaxed)
    }
}
