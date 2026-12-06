use std::fmt;
use std::sync::Arc;

use super::FieldComputer;

/// What gives a computed field its value: a Rust type reading only the
/// values of its record (`compute = Type`), or a method of the model
/// (`compute = "method"`, Odoo's `compute='_compute_x'`), which receives the
/// records' values and the environment, so it may read and search other
/// records, and which modules can override.
#[derive(Clone)]
pub enum ComputeSource {
    Function(Arc<dyn FieldComputer>),
    Method(String),
}

impl fmt::Debug for ComputeSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComputeSource::Function(_) => write!(formatter, "Function"),
            ComputeSource::Method(method) => write!(formatter, "Method({method})"),
        }
    }
}

impl PartialEq for ComputeSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ComputeSource::Function(left), ComputeSource::Function(right)) => {
                Arc::ptr_eq(left, right)
            }
            (ComputeSource::Method(left), ComputeSource::Method(right)) => left == right,
            _ => false,
        }
    }
}
