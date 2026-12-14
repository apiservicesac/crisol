use chrono::{DateTime, Utc};
use mail_parser::{AddressList, MessageParser, TextList};

use super::IncomingAttachment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingEmail {
    pub message_id: Option<String>,
    pub references: Vec<String>,
    pub email_from: Option<String>,
    pub from_address: Option<String>,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub subject: Option<String>,
    pub body_html: String,
    pub date: Option<DateTime<Utc>>,
    pub attachments: Vec<IncomingAttachment>,
}

impl IncomingEmail {
    const UNNAMED: &'static str = "attachment";
    const OCTET_STREAM: &'static str = "application/octet-stream";

    pub fn parse(raw: &[u8]) -> Option<Self> {
        let message = MessageParser::default().parse(raw)?;
        let mut references: Vec<String> = Vec::new();
        for header in [message.in_reply_to(), message.references()] {
            references.extend(Self::identifiers(header));
        }
        let (email_from, from_address) = match message.from().and_then(|from| from.first()) {
            Some(sender) => {
                let address = sender.address().map(str::to_owned);
                let formatted = match (sender.name(), &address) {
                    (Some(name), Some(address)) => Some(format!("\"{name}\" <{address}>")),
                    (None, Some(address)) => Some(address.clone()),
                    _ => None,
                };
                (formatted, address)
            }
            None => (None, None),
        };
        let body_html = match message.body_html(0) {
            Some(html) => html.into_owned(),
            None => message
                .body_text(0)
                .map(|text| Self::text_to_html(&text))
                .unwrap_or_default(),
        };
        let attachments = message
            .attachments()
            .map(|part| IncomingAttachment {
                name: part.attachment_name().unwrap_or(Self::UNNAMED).to_owned(),
                mimetype: part
                    .content_type()
                    .map(|kind| match kind.subtype() {
                        Some(subtype) => format!("{}/{subtype}", kind.ctype()),
                        None => kind.ctype().to_owned(),
                    })
                    .unwrap_or_else(|| Self::OCTET_STREAM.to_owned()),
                content: part.decoded().into_owned(),
            })
            .collect();
        Some(Self {
            message_id: message.message_id().map(|id| format!("<{id}>")),
            references,
            email_from,
            from_address,
            to: Self::addresses(message.to()),
            cc: Self::addresses(message.cc()),
            subject: message.subject().map(str::to_owned),
            body_html,
            date: message
                .date()
                .and_then(|date| DateTime::from_timestamp(date.to_timestamp(), 0)),
            attachments,
        })
    }

    fn identifiers(header: Option<TextList<'_>>) -> Vec<String> {
        header
            .map(|ids| ids.iter().map(|id| format!("<{id}>")).collect())
            .unwrap_or_default()
    }

    fn addresses(header: Option<AddressList<'_>>) -> Vec<String> {
        header
            .map(|list| {
                list.mailboxes()
                    .filter_map(|mailbox| mailbox.address().map(str::to_lowercase))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn text_to_html(text: &str) -> String {
        let escaped = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        escaped
            .split("\n\n")
            .map(|paragraph| format!("<p>{}</p>", paragraph.trim().replace('\n', "<br>")))
            .collect()
    }
}
