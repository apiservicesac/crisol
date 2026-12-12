use std::fmt;

use serde::{Serialize, Serializer};

use super::OperationName;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Operation {
    Read,
    Create,
    Write,
    Unlink,
    Archive,
    Export,
    Import,
    Print,
    Named(OperationName),
}

impl Operation {
    pub const STANDARD: [Self; 8] = [
        Self::Read,
        Self::Create,
        Self::Write,
        Self::Unlink,
        Self::Archive,
        Self::Export,
        Self::Import,
        Self::Print,
    ];

    pub fn parse(code: &str) -> Option<Self> {
        OperationName::new(code).map(Self::from)
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Read => "read",
            Self::Create => "create",
            Self::Write => "write",
            Self::Unlink => "unlink",
            Self::Archive => "archive",
            Self::Export => "export",
            Self::Import => "import",
            Self::Print => "print",
            Self::Named(name) => name.as_str(),
        }
    }

    pub fn is_standard(&self) -> bool {
        !matches!(self, Self::Named(_))
    }

    pub(crate) fn list(operations: &[Self]) -> String {
        operations
            .iter()
            .map(Self::code)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl From<OperationName> for Operation {
    fn from(name: OperationName) -> Self {
        Self::STANDARD
            .into_iter()
            .find(|standard| standard.code() == name.as_str())
            .unwrap_or(Self::Named(name))
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl Serialize for Operation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}
