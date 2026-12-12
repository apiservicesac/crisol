use std::fmt;
use std::sync::Arc;

use super::{AggregateDefinition, ComputeSource, FieldPath, FieldSearch, InverseSource};

#[derive(Clone)]
pub enum FieldComputation {
    SameRecord {
        depends: Vec<FieldPath>,
        computer: ComputeSource,
        stored: bool,
        inverse: Option<InverseSource>,
        search: Option<Arc<dyn FieldSearch>>,
    },
    Aggregate(AggregateDefinition),
}

impl fmt::Debug for FieldComputation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SameRecord {
                depends, stored, ..
            } => {
                write!(
                    formatter,
                    "SameRecord(depends: {depends:?}, stored: {stored})"
                )
            }
            Self::Aggregate(aggregate) => write!(formatter, "Aggregate({aggregate:?})"),
        }
    }
}

impl PartialEq for FieldComputation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::SameRecord {
                    depends: left,
                    computer: left_computer,
                    stored: left_stored,
                    inverse: left_inverse,
                    search: left_search,
                },
                Self::SameRecord {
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
            (Self::Aggregate(left), Self::Aggregate(right)) => left == right,
            _ => false,
        }
    }
}
