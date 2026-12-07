use crate::{PoEntry, PoFile, PoReader, PoString};

/// Writes `.po`/`.pot` files the way Odoo exports them: one `#:` line per
/// reference, strings wrapped at 78 columns and split after line breaks.
pub struct PoWriter;

impl PoWriter {
    pub const WRAP_WIDTH: usize = 78;

    pub fn write(file: &PoFile) -> String {
        let mut output = String::new();
        for comment in &file.header_comments {
            if comment.is_empty() {
                output.push_str("#\n");
            } else {
                output.push_str(&format!("# {comment}\n"));
            }
        }
        let metadata: String = file
            .metadata
            .iter()
            .map(|(key, value)| format!("{key}: {value}\n"))
            .collect();
        Self::field(&mut output, "msgid", "");
        Self::field(&mut output, "msgstr", &metadata);
        for entry in &file.entries {
            output.push('\n');
            Self::entry(&mut output, entry);
        }
        output
    }

    fn entry(output: &mut String, entry: &PoEntry) {
        if !entry.modules.is_empty() {
            let label = if entry.modules.len() > 1 {
                PoReader::MODULES_COMMENT
            } else {
                PoReader::MODULE_COMMENT
            };
            output.push_str(&format!("#. {label} {}\n", entry.modules.join(", ")));
        }
        for comment in &entry.comments {
            output.push_str(&format!("#. {comment}\n"));
        }
        for reference in &entry.references {
            output.push_str(&format!("#: {reference}\n"));
        }
        if !entry.flags.is_empty() {
            output.push_str(&format!("#, {}\n", entry.flags.join(", ")));
        }
        if let Some(context) = &entry.context {
            Self::field(output, "msgctxt", context);
        }
        Self::field(output, "msgid", &entry.source);
        Self::field(output, "msgstr", &entry.translation);
    }

    /// `msgid "short"`, or `msgid ""` followed by one quoted line per piece
    /// when the text has several lines or is too long.
    fn field(output: &mut String, keyword: &str, text: &str) {
        let pieces: Vec<&str> = text.split_inclusive('\n').collect();
        let escaped = PoString::escape(text);
        let lines: Vec<String> = if pieces.len() > 1 {
            pieces.iter().map(|piece| PoString::escape(piece)).collect()
        } else if escaped.chars().count() > Self::WRAP_WIDTH - keyword.len() - 3 {
            Self::wrap(&escaped, Self::WRAP_WIDTH - 2)
        } else {
            output.push_str(&format!("{keyword} \"{escaped}\"\n"));
            return;
        };
        output.push_str(&format!("{keyword} \"\"\n"));
        for line in lines {
            output.push_str(&format!("\"{line}\"\n"));
        }
    }

    /// Greedy wrap that keeps every space and never breaks a word.
    fn wrap(text: &str, width: usize) -> Vec<String> {
        let mut tokens: Vec<String> = Vec::new();
        for character in text.chars() {
            match tokens.last_mut() {
                Some(token) if token.ends_with(' ') == (character == ' ') => token.push(character),
                _ => tokens.push(character.to_string()),
            }
        }
        let mut lines = Vec::new();
        let mut line = String::new();
        for token in tokens {
            if !line.is_empty() && line.chars().count() + token.chars().count() > width {
                lines.push(std::mem::take(&mut line));
            }
            line.push_str(&token);
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
}
