use super::OutgoingAttachment;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutgoingEmail {
    pub email_from: String,
    pub email_to: Vec<String>,
    pub email_cc: Vec<String>,
    pub reply_to: Option<String>,
    pub subject: String,
    pub body_html: String,
    pub message_id: Option<String>,
    pub attachments: Vec<OutgoingAttachment>,
}
