use std::path::PathBuf;

pub(crate) struct BenchOptions {
    pub records: usize,
    pub modules: Vec<String>,
    pub user: Option<String>,
    pub reference: Option<PathBuf>,
}
