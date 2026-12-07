use std::fmt;

use crisol_core::CrisolError;

/// `module.name`, the stable name of a record loaded from a data file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExternalIdentifier {
    pub module: String,
    pub name: String,
}

impl ExternalIdentifier {
    /// Parses `module.name`, or `name` relative to the current module.
    pub fn parse(text: &str, current_module: &str) -> Result<Self, CrisolError> {
        let (module, name) = text.split_once('.').unwrap_or((current_module, text));
        if module.is_empty() || name.is_empty() || name.contains('.') {
            return Err(CrisolError::Validation(format!(
                "invalid external identifier `{text}`"
            )));
        }
        Ok(Self {
            module: module.to_owned(),
            name: name.to_owned(),
        })
    }
}

impl fmt::Display for ExternalIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.module, self.name)
    }
}
