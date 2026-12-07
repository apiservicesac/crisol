use std::time::Duration;

/// One measured step of the benchmark.
pub(crate) struct BenchStep {
    pub name: String,
    pub rows: usize,
    pub elapsed: Duration,
    pub queries: u64,
}

impl BenchStep {
    pub(crate) fn print(&self) {
        let milliseconds = self.elapsed.as_secs_f64() * 1000.0;
        let per_second = if milliseconds > 0.0 {
            self.rows as f64 / (milliseconds / 1000.0)
        } else {
            0.0
        };
        println!(
            "{:<44} {:>9} rows {:>10.1} ms {:>12.0} rows/s {:>5} queries",
            self.name, self.rows, milliseconds, per_second, self.queries
        );
    }
}
