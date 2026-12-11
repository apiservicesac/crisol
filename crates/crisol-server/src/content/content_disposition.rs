// RFC 6266, with an RFC 5987 `filename*` for names beyond ASCII.
pub(crate) struct ContentDisposition;

impl ContentDisposition {
    pub(crate) const INLINE: &'static str = "inline";
    pub(crate) const ATTACHMENT: &'static str = "attachment";

    pub(crate) fn header(disposition: &str, file_name: &str) -> String {
        let ascii: String = file_name
            .chars()
            .map(|character| {
                if character.is_ascii_graphic() && !matches!(character, '"' | '\\' | ';' | ',')
                    || character == ' '
                {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        format!(
            "{disposition}; filename=\"{ascii}\"; filename*=UTF-8''{}",
            Self::percent_encode(file_name)
        )
    }

    fn percent_encode(text: &str) -> String {
        text.bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
                    (byte as char).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect()
    }
}
