use std::borrow::Cow;
use std::fmt;

use serde::{Serialize, Serializer};

use crate::CrisolError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExternalIdentifier {
    module: Cow<'static, str>,
    name: Cow<'static, str>,
}

impl ExternalIdentifier {
    const SEPARATOR: char = '.';

    pub fn new(module: impl Into<Cow<'static, str>>, name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            module: module.into(),
            name: name.into(),
        }
    }

    pub const fn from_static(text: &'static str) -> Self {
        let bytes = text.as_bytes();
        let mut separator = None;
        let mut position = 0;
        while position < bytes.len() {
            if bytes[position] == Self::SEPARATOR as u8 {
                assert!(separator.is_none(), "an external identifier has one dot");
                separator = Some(position);
            }
            position += 1;
        }
        let Some(separator) = separator else {
            panic!("an external identifier is written `module.name`")
        };
        assert!(
            separator > 0 && separator + 1 < bytes.len(),
            "an external identifier is written `module.name`"
        );
        let (module, rest) = text.split_at(separator);
        let (_, name) = rest.split_at(1);
        Self {
            module: Cow::Borrowed(module),
            name: Cow::Borrowed(name),
        }
    }

    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        Self::parse_in(text, "")
    }

    pub fn parse_in(text: &str, current_module: &str) -> Result<Self, CrisolError> {
        let (module, name) = text
            .split_once(Self::SEPARATOR)
            .unwrap_or((current_module, text));
        if module.is_empty() || name.is_empty() || name.contains(Self::SEPARATOR) {
            return Err(CrisolError::Validation(format!(
                "invalid external identifier `{text}`"
            )));
        }
        Ok(Self::new(module.to_owned(), name.to_owned()))
    }

    pub fn module(&self) -> &str {
        &self.module
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl PartialEq<str> for ExternalIdentifier {
    fn eq(&self, text: &str) -> bool {
        text.split_once(Self::SEPARATOR) == Some((self.module(), self.name()))
    }
}

impl fmt::Display for ExternalIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}{}{}", self.module, Self::SEPARATOR, self.name)
    }
}

impl Serialize for ExternalIdentifier {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
