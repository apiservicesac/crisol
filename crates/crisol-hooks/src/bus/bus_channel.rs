use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BusChannel(String);

impl BusChannel {
    pub const SEPARATOR: char = ':';
    pub const RECORD_PREFIX: &'static str = "record";

    pub fn record(model: &str, id: i64) -> Self {
        Self(format!(
            "{}{sep}{model}{sep}{id}",
            Self::RECORD_PREFIX,
            sep = Self::SEPARATOR
        ))
    }

    pub fn personal(model: &str, id: i64) -> Self {
        Self(format!("{model}{}{id}", Self::SEPARATOR))
    }

    pub fn parse_record(text: &str) -> Option<(String, i64)> {
        let rest = text
            .strip_prefix(Self::RECORD_PREFIX)?
            .strip_prefix(Self::SEPARATOR)?;
        let (model, id) = rest.rsplit_once(Self::SEPARATOR)?;
        let id = id.parse().ok().filter(|id| *id > 0)?;
        let valid = !model.is_empty()
            && model.chars().all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || character == '.'
                    || character == '_'
            });
        valid.then(|| (model.to_owned(), id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BusChannel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
