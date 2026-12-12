use std::borrow::Cow;
use std::fmt;

use super::{Operation, OperationName};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NamedPermission {
    model: Cow<'static, str>,
    operation: OperationName,
}

impl NamedPermission {
    pub const fn from_static(text: &'static str) -> Self {
        let bytes = text.as_bytes();
        let mut separator = bytes.len();
        while separator > 0 && bytes[separator - 1] != b'.' {
            separator -= 1;
        }
        assert!(
            separator > 1,
            "a permission is written `<model>.<operation>`"
        );
        let (_, operation) = text.split_at(separator);
        let (model, _) = text.split_at(separator - 1);
        Self {
            model: Cow::Borrowed(model),
            operation: OperationName::from_static(operation),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let (model, operation) = text
            .rsplit_once('.')
            .filter(|(model, _)| !model.is_empty())?;
        Some(Self {
            model: Cow::Owned(model.to_owned()),
            operation: OperationName::new(operation)?,
        })
    }

    #[must_use]
    pub fn for_model(self, model: &str) -> Self {
        Self {
            model: Cow::Owned(model.to_owned()),
            operation: self.operation,
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn operation(&self) -> Operation {
        self.operation.clone().into()
    }
}

impl fmt::Display for NamedPermission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.model, self.operation.as_str())
    }
}
