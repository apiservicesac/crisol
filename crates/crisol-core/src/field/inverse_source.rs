use std::fmt;
use std::sync::Arc;

use super::FieldInverse;

/// What writing a computed field does: a Rust type turning the written
/// values into values of other fields (`inverse = Type`), or a method of the
/// model (`inverse = "method"`, Odoo's `inverse='_inverse_x'`) that receives
/// the written values and the environment and answers those values.
#[derive(Clone)]
pub enum InverseSource {
    Function(Arc<dyn FieldInverse>),
    Method(String),
}

impl fmt::Debug for InverseSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InverseSource::Function(_) => write!(formatter, "Function"),
            InverseSource::Method(method) => write!(formatter, "Method({method})"),
        }
    }
}

impl PartialEq for InverseSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (InverseSource::Function(left), InverseSource::Function(right)) => {
                Arc::ptr_eq(left, right)
            }
            (InverseSource::Method(left), InverseSource::Method(right)) => left == right,
            _ => false,
        }
    }
}
