use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// The text of a message's body, cut to `LENGTH` characters (Odoo's
/// `mail.message.preview`), for lists and the inbox.
pub struct MessagePreview;

impl MessagePreview {
    pub const LENGTH: usize = 190;

    /// The text of an HTML fragment: tags removed, spaces collapsed.
    pub fn text_of(html: &str) -> String {
        let mut text = String::with_capacity(html.len());
        let mut in_tag = false;
        for character in html.chars() {
            match character {
                '<' => {
                    in_tag = true;
                    text.push(' ');
                }
                '>' => in_tag = false,
                other if !in_tag => text.push(other),
                _ => {}
            }
        }
        let decoded = text
            .replace("&nbsp;", " ")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        decoded.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

impl FieldComputer for MessagePreview {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let body = record
            .get("body")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let text = Self::text_of(body);
        if text.is_empty() {
            return Ok(Value::Null);
        }
        let mut preview: String = text.chars().take(Self::LENGTH).collect();
        if text.chars().count() > Self::LENGTH {
            preview.push_str("...");
        }
        Ok(Value::Text(preview))
    }
}
