#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeTerm {
    pub module: &'static str,
    pub source: &'static str,
    pub path: &'static str,
}

impl CodeTerm {
    pub const fn new(module: &'static str, source: &'static str, path: &'static str) -> Self {
        Self {
            module,
            source,
            path,
        }
    }
}
