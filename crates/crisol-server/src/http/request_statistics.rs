use std::sync::atomic::{AtomicU64, Ordering};

/// Statements the requests of a server ran, like the query count of
/// Odoo's request log: each finished request adds its own and logs it.
/// Tests check query budgets of endpoints with it.
#[derive(Debug, Default)]
pub struct RequestStatistics {
    statements: AtomicU64,
}

impl RequestStatistics {
    pub fn record(&self, statements: u64) {
        self.statements.fetch_add(statements, Ordering::Relaxed);
        tracing::debug!(statements, "request finished");
    }

    /// Statements run by the requests finished so far.
    pub fn statements(&self) -> u64 {
        self.statements.load(Ordering::Relaxed)
    }
}
