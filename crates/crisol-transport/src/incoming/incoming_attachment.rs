#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingAttachment {
    pub name: String,
    pub mimetype: String,
    pub content: Vec<u8>,
}
