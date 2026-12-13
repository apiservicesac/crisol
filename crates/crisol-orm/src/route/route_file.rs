#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteFile {
    pub content: Vec<u8>,
    pub mimetype: String,
    pub file_name: String,
    pub download: bool,
}
