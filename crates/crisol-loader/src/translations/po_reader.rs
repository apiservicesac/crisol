use super::po_message_part::PoMessagePart;
use crate::{LoaderError, PoEntry, PoFile, PoReference, PoString};

/// Reads gettext `.po`/`.pot` files in Odoo's flavour: `#. module:` and
/// other extracted comments, `#:` references (`model:`, `model_terms:`,
/// `code:`), `#,` flags, `msgctxt`, multi-line strings and escapes. Obsolete
/// (`#~`) entries are skipped; plural forms are refused (Odoo has none).
pub struct PoReader {
    path: String,
    file: PoFile,
    entry: PoEntry,
    part: PoMessagePart,
    has_message: bool,
    obsolete: bool,
    header_read: bool,
}

impl PoReader {
    pub(crate) const MODULE_COMMENT: &'static str = "module:";
    pub(crate) const MODULES_COMMENT: &'static str = "modules:";

    pub fn read(path: &str, content: &str) -> Result<PoFile, LoaderError> {
        let mut reader = Self {
            path: path.to_owned(),
            file: PoFile::default(),
            entry: PoEntry::default(),
            part: PoMessagePart::None,
            has_message: false,
            obsolete: false,
            header_read: false,
        };
        let content = content.strip_prefix('\u{feff}').unwrap_or(content);
        for (index, line) in content.lines().enumerate() {
            reader
                .line(line.trim())
                .map_err(|reason| LoaderError::Translation {
                    path: reader.path.clone(),
                    line: index + 1,
                    reason,
                })?;
        }
        reader.finish_entry();
        Ok(reader.file)
    }

    fn line(&mut self, line: &str) -> Result<(), String> {
        if line.is_empty() {
            self.finish_entry();
            return Ok(());
        }
        if line.starts_with("#~") {
            self.obsolete = true;
            return Ok(());
        }
        if let Some(comment) = line.strip_prefix("#.") {
            self.finish_if_complete();
            self.extracted_comment(comment.trim());
            return Ok(());
        }
        if let Some(occurrences) = line.strip_prefix("#:") {
            self.finish_if_complete();
            self.entry.references.extend(
                occurrences
                    .split_whitespace()
                    .filter_map(PoReference::parse),
            );
            return Ok(());
        }
        if let Some(flags) = line.strip_prefix("#,") {
            self.finish_if_complete();
            self.entry.flags.extend(
                flags
                    .split(',')
                    .map(str::trim)
                    .filter(|flag| !flag.is_empty())
                    .map(str::to_owned),
            );
            return Ok(());
        }
        if let Some(comment) = line.strip_prefix('#') {
            if !self.header_read && !self.has_message {
                let comment = comment.strip_prefix(' ').unwrap_or(comment);
                self.file.header_comments.push(comment.to_owned());
            }
            return Ok(());
        }
        if line.starts_with("msgid_plural") || line.starts_with("msgstr[") {
            return Err("plural forms are not supported".to_owned());
        }
        if let Some(text) = line.strip_prefix("msgctxt") {
            self.finish_if_complete();
            self.entry.context = Some(Self::unquote(text)?);
            self.part = PoMessagePart::Context;
            return Ok(());
        }
        if let Some(text) = line.strip_prefix("msgid") {
            if self.part != PoMessagePart::Context {
                self.finish_if_complete();
            }
            self.entry.source = Self::unquote(text)?;
            self.part = PoMessagePart::Source;
            self.has_message = true;
            return Ok(());
        }
        if let Some(text) = line.strip_prefix("msgstr") {
            if self.part != PoMessagePart::Source {
                return Err("`msgstr` without `msgid`".to_owned());
            }
            self.entry.translation = Self::unquote(text)?;
            self.part = PoMessagePart::Translation;
            return Ok(());
        }
        if line.starts_with('"') {
            let text = Self::unquote(line)?;
            match self.part {
                PoMessagePart::Context => {
                    self.entry.context.get_or_insert_default().push_str(&text)
                }
                PoMessagePart::Source => self.entry.source.push_str(&text),
                PoMessagePart::Translation => self.entry.translation.push_str(&text),
                PoMessagePart::None => return Err("string outside a message".to_owned()),
            }
            return Ok(());
        }
        Err(format!("unexpected line `{line}`"))
    }

    fn extracted_comment(&mut self, comment: &str) {
        let modules = comment
            .strip_prefix(Self::MODULES_COMMENT)
            .or_else(|| comment.strip_prefix(Self::MODULE_COMMENT));
        match modules {
            Some(modules) => self.entry.modules.extend(
                modules
                    .split(',')
                    .map(str::trim)
                    .filter(|module| !module.is_empty())
                    .map(str::to_owned),
            ),
            None if !comment.is_empty() => self.entry.comments.push(comment.to_owned()),
            None => {}
        }
    }

    /// A comment after a complete message starts the next entry, even
    /// without a blank line in between.
    fn finish_if_complete(&mut self) {
        if self.part == PoMessagePart::Translation {
            self.finish_entry();
        }
    }

    fn finish_entry(&mut self) {
        let entry = std::mem::take(&mut self.entry);
        let complete = self.has_message && !self.obsolete;
        self.part = PoMessagePart::None;
        self.has_message = false;
        self.obsolete = false;
        if !complete {
            return;
        }
        if entry.is_header() && !self.header_read {
            self.header_read = true;
            self.file.metadata = entry
                .translation
                .lines()
                .filter_map(|line| line.split_once(':'))
                .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
                .collect();
            return;
        }
        self.header_read = true;
        self.file.entries.push(entry);
    }

    fn unquote(text: &str) -> Result<String, String> {
        PoString::unquote(text).ok_or_else(|| format!("malformed string `{}`", text.trim()))
    }
}
