#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedKey {
    pub der: Vec<u8>,
    pub public: bool,
}
