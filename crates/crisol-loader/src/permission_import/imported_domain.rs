#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportedDomain {
    Records(Option<String>),
    Related(String),
}
