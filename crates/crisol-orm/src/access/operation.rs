use std::borrow::Cow;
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
        Self::standard(code)
            .or_else(|| OperationName::new(Cow::Owned(code.to_owned())).map(Self::Named))
    }

    const fn standard(code: &str) -> Option<Self> {
        Some(match code.as_bytes() {
            b"read" => Self::Read,
            b"create" => Self::Create,
            b"write" => Self::Write,
            b"unlink" => Self::Unlink,
            b"archive" => Self::Archive,
            b"export" => Self::Export,
            b"import" => Self::Import,
            b"print" => Self::Print,
            _ => return None,
        })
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

    pub fn from_permission(model: &str, permission: &str) -> Option<Self> {
        permission
            .strip_prefix(model)
            .and_then(|rest| rest.strip_prefix('.'))
            .and_then(Self::parse)
    }

    pub(crate) fn list(operations: &[Self]) -> String {
        operations
            .iter()
            .map(Self::code)
            .collect::<Vec<_>>()
            .join(", ")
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
