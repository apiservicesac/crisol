/// A file attached to an outgoing email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingAttachment {
    pub name: String,
    pub mimetype: String,
    pub content: Vec<u8>,
}
