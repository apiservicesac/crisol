#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredContent {
    pub checksum: String,
    pub file_size: i64,
    pub mimetype: String,
}
