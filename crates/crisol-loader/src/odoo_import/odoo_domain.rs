#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OdooDomain {
    Records(Option<String>),
    Related(String),
}
