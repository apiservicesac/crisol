use std::path::PathBuf;

/// The options of `crisol bench`.
pub(crate) struct BenchOptions {
    pub records: usize,
    /// Modules installed in the benchmark database besides `bench`.
    pub modules: Vec<String>,
    /// The login the contact steps run as, with their permissions.
    pub user: Option<String>,
    /// Query budgets to check the run against.
    pub reference: Option<PathBuf>,
}
