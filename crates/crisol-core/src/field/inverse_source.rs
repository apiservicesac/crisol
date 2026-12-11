use std::fmt;
use std::sync::Arc;

use super::FieldInverse;

#[derive(Clone)]
pub enum InverseSource {
    Function(Arc<dyn FieldInverse>),
    Method(String),
}

impl fmt::Debug for InverseSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Function(_) => write!(formatter, "Function"),
            Self::Method(method) => write!(formatter, "Method({method})"),
        }
    }
}

impl PartialEq for InverseSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Function(left), Self::Function(right)) => Arc::ptr_eq(left, right),
            (Self::Method(left), Self::Method(right)) => left == right,
            _ => false,
        }
    }
}
