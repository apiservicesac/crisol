use std::fmt;
use std::sync::Arc;

use super::{AggregateDefinition, ComputeSource, FieldSearch, InverseSource};

/// How a computed field gets its value. There are no implicit cascades:
/// a field depends either on its own record or on one one2many.
#[derive(Clone)]
pub enum FieldComputation {
    /// Computed per record from its declared dependencies (fields of the
    /// record and paths through many2one fields); a method computer may
    /// also read other records through the environment. Stored fields are
    /// recomputed in the same write when a dependency changes; the others
    /// (Odoo's default `store=False`) are computed each time they are read.
    SameRecord {
        depends: Vec<String>,
        computer: ComputeSource,
        stored: bool,
        /// Makes the field writable: written values go through it.
        inverse: Option<InverseSource>,
        /// Makes a field without a column searchable.
        search: Option<Arc<dyn FieldSearch>>,
    },
    /// Stored, refreshed with one set-based UPDATE when the children change.
    Aggregate(AggregateDefinition),
}

impl fmt::Debug for FieldComputation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldComputation::SameRecord {
                depends, stored, ..
            } => {
                write!(
                    formatter,
                    "SameRecord(depends: {depends:?}, stored: {stored})"
                )
            }
            FieldComputation::Aggregate(aggregate) => write!(formatter, "Aggregate({aggregate:?})"),
        }
    }
}

impl PartialEq for FieldComputation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                FieldComputation::SameRecord {
                    depends: left,
                    computer: left_computer,
                    stored: left_stored,
                    inverse: left_inverse,
                    search: left_search,
                },
                FieldComputation::SameRecord {
                    depends: right,
                    computer: right_computer,
                    stored: right_stored,
                    inverse: right_inverse,
                    search: right_search,
                },
            ) => {
                left == right
                    && left_stored == right_stored
                    && left_computer == right_computer
                    && left_inverse == right_inverse
                    && match (left_search, right_search) {
                        (Some(left), Some(right)) => Arc::ptr_eq(left, right),
                        (None, None) => true,
                        _ => false,
                    }
            }
            (FieldComputation::Aggregate(left), FieldComputation::Aggregate(right)) => {
                left == right
            }
            _ => false,
        }
    }
}
