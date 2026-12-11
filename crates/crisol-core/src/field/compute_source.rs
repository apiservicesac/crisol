use std::fmt;
use std::sync::Arc;

use super::FieldComputer;

#[derive(Clone)]
pub enum ComputeSource {
    Function(Arc<dyn FieldComputer>),
    Method(String),
}

impl fmt::Debug for ComputeSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Function(_) => write!(formatter, "Function"),
            Self::Method(method) => write!(formatter, "Method({method})"),
        }
    }
}

impl PartialEq for ComputeSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Function(left), Self::Function(right)) => Arc::ptr_eq(left, right),
            (Self::Method(left), Self::Method(right)) => left == right,
            _ => false,
        }
    }
}
