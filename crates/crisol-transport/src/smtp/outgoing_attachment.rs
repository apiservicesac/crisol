#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingAttachment {
    pub name: String,
    pub mimetype: String,
    pub content: Vec<u8>,
}
