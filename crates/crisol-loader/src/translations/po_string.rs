/// Quoting of `.po` strings: C-style escapes inside double quotes.
pub(crate) struct PoString;

impl PoString {
    /// `"Say \"hi\"\n"` → `Say "hi"` plus a newline. `None` when the text is not quoted.
    pub(crate) fn unquote(quoted: &str) -> Option<String> {
        let inner = quoted.trim().strip_prefix('"')?.strip_suffix('"')?;
        let mut text = String::with_capacity(inner.len());
        let mut characters = inner.chars();
        while let Some(character) = characters.next() {
            if character != '\\' {
                text.push(character);
                continue;
            }
            match characters.next()? {
                'n' => text.push('\n'),
                't' => text.push('\t'),
                'r' => text.push('\r'),
                'a' => text.push('\u{7}'),
                'b' => text.push('\u{8}'),
                'f' => text.push('\u{c}'),
                'v' => text.push('\u{b}'),
                other => text.push(other),
            }
        }
        Some(text)
    }

    pub(crate) fn escape(text: &str) -> String {
        let mut escaped = String::with_capacity(text.len());
        for character in text.chars() {
            match character {
                '\\' => escaped.push_str("\\\\"),
                '"' => escaped.push_str("\\\""),
                '\n' => escaped.push_str("\\n"),
                '\t' => escaped.push_str("\\t"),
                '\r' => escaped.push_str("\\r"),
                other => escaped.push(other),
            }
        }
        escaped
    }
}
