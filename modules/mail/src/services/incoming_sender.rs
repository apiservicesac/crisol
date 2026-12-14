#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingSender {
    pub author_id: Option<i64>,
    pub email_from: String,
    pub message_id: Option<String>,
}
