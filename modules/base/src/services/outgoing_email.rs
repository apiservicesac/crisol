use super::OutgoingAttachment;

/// An email ready to send: addresses as `"Name" <address>` or bare.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutgoingEmail {
    pub email_from: String,
    pub email_to: Vec<String>,
    pub email_cc: Vec<String>,
    pub reply_to: Option<String>,
    pub subject: String,
    /// The HTML body; a plain text alternative is derived from it.
    pub body_html: String,
    /// The `Message-Id` header, `<...>`.
    pub message_id: Option<String>,
    pub attachments: Vec<OutgoingAttachment>,
}
