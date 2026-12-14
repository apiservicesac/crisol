pub struct EmailNormalizer;

impl EmailNormalizer {
    pub fn normalize(text: &str) -> Option<String> {
        let address = match (text.rfind('<'), text.rfind('>')) {
            (Some(start), Some(end)) if start < end => &text[start + 1..end],
            _ => text,
        };
        let address = address
            .trim()
            .trim_matches(|character| character == '"' || character == '\'');
        let (local, domain) = address.split_once('@')?;
        if local.is_empty() || domain.is_empty() || address.contains(char::is_whitespace) {
            return None;
        }
        Some(address.to_lowercase())
    }
}
